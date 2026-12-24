# SPDX-License-Identifier: GPL-3.0-only
"""Exercise fast-forward plans against local branches and changing references."""
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def exercise(app, work):
    upstream = work / "source"
    clone = work / "clone"
    env = dict(os.environ, HOME=str(work), GIT_CONFIG_NOSYSTEM="1",
               GIT_CONFIG_GLOBAL=os.devnull, GIT_ALLOW_PROTOCOL="file",
               GIT_AUTHOR_NAME="Fixture", GIT_COMMITTER_NAME="Fixture",
               GIT_AUTHOR_EMAIL="fixture@example.test", GIT_COMMITTER_EMAIL="fixture@example.test")
    for key in ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR"):
        env.pop(key, None)

    def git(folder, *args):
        return subprocess.check_output(["git", *args], cwd=folder, text=True,
                                       env=env, timeout=30).strip()

    def commit(folder, name):
        (folder / name).write_text(name, encoding="utf-8")
        git(folder, "add", name)
        git(folder, "commit", "-qm", name)
        return git(folder, "rev-parse", "HEAD")

    git(work, "init", "-q", "-b", "main", str(upstream))
    base = commit(upstream, "base")
    git(work, "clone", "-q", str(upstream), str(clone))
    address = git(clone, "remote", "get-url", "origin")

    def probe(mode, expected, url=address):
        value = subprocess.check_output([app, mode, url], cwd=clone, env=env,
                                        text=True, timeout=30).strip()
        assert value == expected, (mode, value, expected)

    def paused(change, expected):
        # The driver flushes the fetched status before reading a line.
        # No sleeps or polling the filesystem to guess when to change it.
        with ThreadPoolExecutor(max_workers=1) as pool, subprocess.Popen(
                [app, "apply", address], cwd=clone, stdin=subprocess.PIPE,
                stdout=subprocess.PIPE, text=True, env=env) as process:
            try:
                status = pool.submit(process.stdout.readline).result(timeout=30)
                assert status == "behind\n", status
                change()
                output, _ = process.communicate("continue\n", timeout=30)
                assert process.returncode == 0 and output.strip() == expected, (output, expected)
            finally:
                if process.poll() is None:
                    process.kill()

    def check_unmoved():
        assert git(clone, "rev-parse", "HEAD") == base
        assert not (clone / "next").exists()

    probe("status", "ready")
    probe("status", "origin_mismatch", address + "/different")
    probe("fetch", "up_to_date")
    target = commit(upstream, "next")
    probe("fetch", "behind")
    check_unmoved()

    local = clone / "untracked"
    paused(lambda: local.write_text("keep", encoding="ascii"), "dirty")
    check_unmoved()
    assert local.read_text() == "keep"
    local.unlink()

    paused(lambda: git(clone, "remote", "set-url", "origin", address + "/other"), "origin_mismatch")
    check_unmoved()
    git(clone, "remote", "set-url", "origin", address)
    paused(lambda: git(clone, "update-ref", "refs/remotes/origin/main", base),
           "error upstream changed during fetch")
    check_unmoved()
    paused(lambda: git(clone, "checkout", "-qb", "other"), "error branch changed during fetch")
    check_unmoved()
    git(clone, "checkout", "-q", "main")
    paused(lambda: None, "pulled")
    assert git(clone, "rev-parse", "HEAD") == target
    assert (clone / "next").read_text() == "next"
    probe("update", "up_to_date")
    git(clone, "checkout", "-q", "--detach")
    probe("status", "detached")
    git(clone, "checkout", "-q", "other")
    probe("fetch", "no_upstream other")
    probe("update", "error other has no upstream")
    git(clone, "checkout", "-q", "main")
    commit(clone, "mine")
    probe("fetch", "ahead origin/main")
    probe("update", "ahead")
    commit(upstream, "theirs")
    probe("fetch", "diverged origin/main")
    probe("update", "diverged")
    assert not (clone / "theirs").exists()


for driver in sys.argv[1:] or [ROOT / "build/rustv2"]:
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder).resolve()
        binary = work / ("update.exe" if os.name == "nt" else "update")
        subprocess.run([driver, "build", ROOT / "tests/programs/storage/git_updates.rv", "-o", binary],
                       check=True, timeout=150)
        exercise(binary, work)
print("Git inspection, stale plans, fast-forward, ahead and divergent histories passed")
