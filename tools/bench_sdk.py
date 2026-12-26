# SPDX-License-Identifier: GPL-3.0-only
"""Measure source SDK builds in a fresh export of a trusted local commit."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import resource
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def digest(path):
    return hashlib.sha256(path.read_bytes()).digest()


def measure(commit, jobs, directory, target="compiler"):
    # Archive extraction is independent of the current checkout and outside
    # the timed region. Start with empty Cargo targets and no SDK outputs.
    with subprocess.Popen(["git", "archive", commit], cwd=ROOT, stdout=subprocess.PIPE) as source:
        subprocess.run(["tar", "-xf", "-"], stdin=source.stdout, cwd=directory, check=True)
        if source.wait():
            raise RuntimeError("could not export revision")
    env = dict(os.environ, CARGO_BUILD_JOBS=str(jobs), CARGO_NET_OFFLINE="true")
    for key in ("RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_TARGET_DIR", "RUSTV_SDK", "MAKEFLAGS"):
        env.pop(key, None)
    env["TMPDIR"] = str(directory / "tmp")
    (directory / "tmp").mkdir()
    sdk = directory / "build"
    if target == "direct-sdk":
        sdk = sdk / "direct-sdk"
    exe = sdk / ("rustv" if target == "direct-sdk" else "rustv1")
    result = {}

    def build(name):
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        start = time.monotonic()
        subprocess.run(["make", f"-j{jobs}", target], cwd=directory, env=env, stdout=sys.stderr, check=True)
        elapsed = time.monotonic() - start
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        result[name] = {
            "elapsed_s": round(elapsed, 3),
            "cpu_s": round(after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime, 3)
        }
        print(name, result[name], file=sys.stderr, flush=True)

    build("clean")
    executable = digest(exe)
    version = digest(sdk / "sdk.version")
    if target == "direct-sdk":
        if (directory / "build/librustv_modules.rlib").exists():
            raise RuntimeError("direct build also compiled the host SDK")
        if any((sdk / "stdlib-deps").glob("*serde*")):
            raise RuntimeError("unexpected Serde library in direct SDK")
    build("unchanged")
    if executable != digest(exe):
        raise RuntimeError("unchanged build changed the compiler")
    if version != digest(sdk / "sdk.version"):
        raise RuntimeError("unchanged build changed the SDK identity")
    # The compiler itself embeds binary.rv for synchronous hosts. An
    # edit to csv.rv rebuilds the library alone. Verify both outcomes.
    for name, stage in [("csv", "library_edit"), ("binary", "embedded_edit")]:
        generated = directory / f"build/{name}.rs"
        original = digest(generated)
        # A reference revision may have an older source layout.
        matches = list((directory / "core").rglob(f"{name}.rv"))
        if len(matches) != 1:
            raise RuntimeError(f"expected one source for {name}, found {matches}")
        with matches[0].open("a", encoding="utf-8") as source:
            source.write("\nfn _sdk_build_probe(int n) -> int { n + 1 }\n")
        build(stage)
        if original == digest(generated):
            raise RuntimeError(f"{stage} left the generated module unchanged")
        if (executable != digest(exe)) != (stage == "embedded_edit"):
            raise RuntimeError(f"unexpected compiler change for {stage}")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--revision", default="HEAD", help="trusted local commit to build")
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--target", choices=("compiler", "direct-sdk"), default="compiler",
                        help="choose the native SDK build to measure (default: compiler)")
    args = parser.parse_args()
    if args.jobs < 1:
        parser.error("provide a positive job count")
    commit = git("rev-parse", "--verify", "--end-of-options", args.revision + "^{commit}")
    (ROOT / "build").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="sdk-benchmark-", dir=ROOT / "build") as temp:
        data = measure(commit, args.jobs, Path(temp), args.target)
    print(json.dumps({"revision": commit, "jobs": args.jobs, "target": args.target, "builds": data,
                      "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip()}, indent=2))


if __name__ == "__main__":
    main()
