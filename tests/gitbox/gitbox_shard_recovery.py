"""Recover interrupted immutable shard rewrites via the public Gitbox sync CLI."""

from contextlib import ExitStack
from http.server import ThreadingHTTPServer
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import threading

import pyarrow.parquet as pq

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))
from gitbox_parity import forge, snapshot, stable_index_stderr


def git(root, *args):
    return subprocess.check_output(
        ["git", "-C", root, *args], stderr=subprocess.PIPE
    ).strip()


def sidecar(part):
    return part.with_name(f".{part.name}.manifest.json")


def check_manifests(part):
    # Embedded bytes participate in the sidecar digest. Equivalent JSON
    # with changed whitespace or field order would invalidate old files.
    raw = pq.read_metadata(part).metadata[b"gitbox.parquet-shard.manifest.v1"]
    record = json.loads(raw)
    assert record["schema_version"] == "gitbox.parquet-shard.v1"
    assert raw == json.dumps(record, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()
    contents = sidecar(part).read_bytes()
    manifest = json.loads(contents)
    assert contents == json.dumps(manifest, ensure_ascii=False, sort_keys=True, indent=2).encode()
    assert manifest["embedded_manifest_sha1"] == hashlib.sha1(raw).hexdigest()
    assert manifest["output_sha1"] == hashlib.sha1(part.read_bytes()).hexdigest()
    assert manifest["output_size"] == part.stat().st_size
    assert manifest["rows"] == len(record["inputs"])


def check_worker(program, part, scratch):
    def invoke(root, op, body="null", *, rejected=False):
        reply = subprocess.run([program, "--rustv-library", "shard-" + op, root],
                               input=body.encode(), capture_output=True, timeout=60)
        if rejected:
            assert reply.returncode != 0 and not reply.stdout, (body, reply)
            return
        assert reply.returncode == 0, (op, body, reply.stderr)
        return json.loads(reply.stdout)

    # Reject the entire request before the worker creates the dataset.
    target = scratch / "parquet"
    for invalid in ('{"target_bytes":1}', '[2,1]', '[1,false,null]', '[-1,false]',
                    '[18446744073709551616,true]', '[0,false]', '[1,false]x',
                    '{"target_bytes":1,"remove_inputs":true,"remove_inputs":false}'):
        invoke(target, "write", invalid, rejected=True)
    for invalid in ('[["a","b","c","d"],{}]', '[[1,2,3,4]]', '{}'):
        invoke(target, "retire", invalid, rejected=True)
    assert not scratch.exists()

    scratch.mkdir()
    zeros = dict.fromkeys(("shards_written", "rows_written", "existing_shards", "existing_rows",
                           "existing_bytes", "duplicate_inputs", "input_files_removed",
                           "rows_superseded", "parts_rewritten", "output_bytes"), 0)
    assert invoke(target, "write", '[18446744073709551615,false]') == zeros
    assert invoke(target, "write", '{"remove_inputs":true,"extra":1,"target_bytes":1}') == zeros
    assert invoke(target, "retire", '[]') == {key: 0 for key in (
        "rows_superseded", "parts_rewritten", "shards_written", "output_bytes")}
    assert invoke(target, "loose") is False
    assert invoke(target, "index") == {"exports": [], "stable": []}

    # Compare identities from the same files as the checksum pass.
    packet = invoke(part.parent.parent / "parquet", "index")
    assert len(packet["exports"]) == len(packet["stable"]) == 1, packet
    fingerprint, entry = packet["exports"][0]
    stable, copy = packet["stable"][0]
    assert fingerprint and entry == copy and entry["path"] == part.name, packet
    assert stable["commit_id"] and stable["candidate"]["repo_path"], stable
    for key, path in (("part_identity", part), ("sidecar_identity", sidecar(part))):
        identity = entry[key]
        stat = path.stat()
        assert identity["size"] == stat.st_size
        if os.name == "posix":
            assert (identity["device"], identity["inode"]) == (stat.st_dev, stat.st_ino)
            for field, value in (("modified", stat.st_mtime_ns), ("changed", stat.st_ctime_ns)):
                assert (identity[field + "_seconds"],
                        identity[field + "_nanoseconds"]) == divmod(value, 10**9)
        else:
            when = identity["modified"]
            assert (when["secs_since_epoch"], when["nanos_since_epoch"]) == divmod(stat.st_mtime_ns, 10**9)


def interrupted_state(parts, replacements, phase):
    # Reproduce the directory structure, schema and write ordering in
    # parquet_shard.rs::execute_rewrite_plan / finish_rewrite_transaction.
    tx = parts / ".gitbox-shard-rewrite-12345-1-0"
    staged = tx / "new"
    retired = tx / "old"
    staged.mkdir(parents=True)
    retired.mkdir()
    old = parts / "part-00000.parquet"
    new = staged / "part-00001.parquet"
    journal = {
        "schema_version": "gitbox.parquet-shard-rewrite.v1",
        "phase": phase,
        "old_parts": [old.name],
        "new_parts": [new.name],
    }
    (tx / "journal.json").write_text(json.dumps(journal, sort_keys=True, indent=2))
    shutil.copy2(replacements / new.name, new)
    shutil.copy2(replacements / sidecar(new).name, sidecar(new))
    if phase == "ready":
        # Both verified replacement files are already visible. The old part
        # was renamed to the retirement directory immediately before its sidecar.
        os.link(sidecar(new), parts / sidecar(new).name)
        os.link(new, parts / new.name)
        old.rename(retired / old.name)
    return tx


program = Path(sys.argv[1]).resolve()
reference = os.getenv("GITBOX_REFERENCE_CLI")
programs = [("rustv", program)]
if reference:
    programs.insert(0, ("upstream", Path(reference).resolve()))

with tempfile.TemporaryDirectory() as temp, ExitStack() as stack:
    root = Path(temp)
    source = root / "repository"
    mirror = root / "mirror"
    parts = mirror / ".gitbox/parquet-shards"
    loose = mirror / ".gitbox/parquet/ktheindifferent/gitbox.parquet"
    source.mkdir()
    git(source, "init", "-q", "-b", "main")
    git(source, "config", "user.name", "Test")
    git(source, "config", "user.email", "test@example.test")
    (source / "main.rs").write_text("one\n")
    git(source, "add", "main.rs")
    git(source, "commit", "-qm", "first")
    remote = root / "fixture.git"
    git(root, "clone", "--bare", "-q", source, remote)
    server = stack.enter_context(ThreadingHTTPServer(("127.0.0.1", 0), forge(root)))
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    stack.callback(thread.join)
    stack.callback(server.shutdown)

    def sync(candidate, shard=True, cache=None):
        name, binary = candidate
        cmd = [
            binary,
            "sync",
            mirror,
            "--no-default-config",
            "--https",
            "--api-url",
            f"http://127.0.0.1:{server.server_port}",
            "--token-env",
            "PARITY_TOKEN",
            "--parquet",
            "--json",
        ]
        if shard:
            cmd.append("--parquet-shard")
        env = {
            "HOME": str(root),
            "PATH": os.defpath if name == "upstream" else "",
            "GIT_CONFIG_NOSYSTEM": "1",
            "NO_PROXY": "127.0.0.1",
            "PARITY_TOKEN": "fixture",
        }
        if cache:
            env["XDG_CACHE_HOME"] = str(cache)
        proc = subprocess.run(cmd, env=env, capture_output=True, timeout=120)
        assert proc.returncode == 0, (name, proc.stdout, proc.stderr)
        summary = json.loads(proc.stdout.splitlines()[-1])
        assert summary["event"] == "summary" and summary["failed"] == 0, summary
        return proc.stdout, proc.stderr, summary

    # Use real exports and manifests for both commits. An uninterrupted run
    # provides the expected bytes, without depending on Arrow's writer details.
    producer = programs[0]
    sync(producer)
    old = parts / "part-00000.parquet"
    assert old.is_file() and sidecar(old).is_file()
    check_manifests(old)
    check_worker(program, old, root / "worker")
    (source / "main.rs").write_text("two\n")
    git(source, "commit", "-qam", "second")
    git(source, "push", "-q", remote, "main")
    commit = git(source, "rev-parse", "HEAD").decode()
    sync(producer, shard=False)
    assert loose.is_file() and sidecar(loose).is_file() and old.is_file()
    before = root / "old-part-and-new-input"
    shutil.copytree(mirror, before, symlinks=True)
    sync(producer)
    new = parts / "part-00001.parquet"
    assert new.is_file() and not old.exists() and not loose.exists()
    check_manifests(new)
    assert pq.read_table(new, columns=["commit_id"]).column(0).to_pylist() == [commit]
    expected = snapshot(mirror / ".gitbox")
    replacements = root / "completed-shards"
    shutil.copytree(parts, replacements)

    for phase in ("preparing", "ready"):
        traces = []
        for candidate in programs:
            shutil.rmtree(mirror)
            shutil.copytree(before, mirror, symlinks=True)
            tx = interrupted_state(parts, replacements, phase)
            cache = root / f"cache-{phase}-{candidate[0]}"
            output, errors, recovery = sync(candidate, cache=cache)
            assert recovery["parquet_inputs_removed"] == 1, recovery
            # The preparing transaction rolls back and the loose row must be
            # repacked. The ready transaction already published it durably.
            rewrites = 1 if phase == "preparing" else 0
            assert recovery["parquet_parts_rewritten"] == rewrites, recovery
            assert recovery["parquet_rows_superseded"] == rewrites, recovery
            assert (
                not tx.exists() and not loose.exists() and not sidecar(loose).exists()
            )
            assert snapshot(mirror / ".gitbox") == expected, (candidate, phase)
            # A repeat run cannot republish or rewrite the already verified part.
            stamps = [
                (p.stat().st_ino, p.stat().st_mtime_ns) for p in (new, sidecar(new))
            ]
            repeated, repeat_errors, again = sync(candidate, cache=cache)
            assert (
                again["parquet_inputs_removed"] == again["parquet_shards_written"] == 0
            )
            assert stamps == [
                (p.stat().st_ino, p.stat().st_mtime_ns) for p in (new, sidecar(new))
            ]
            assert snapshot(mirror / ".gitbox") == expected
            traces.append((output, stable_index_stderr(errors), repeated, stable_index_stderr(repeat_errors)))
        assert all(trace == traces[0] for trace in traces), (phase, traces)
