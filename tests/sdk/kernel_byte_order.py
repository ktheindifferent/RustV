# SPDX-License-Identifier: GPL-3.0-only
"""Run the RustV kernel contracts on big-endian PowerPC64 through QEMU."""
import argparse
from pathlib import Path
import shutil
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import contract_kernels
import contracts

TARGET = "powerpc64-unknown-linux-musl"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("suites", nargs="*", help="kernel suites, defaults to all kernels")
    parser.add_argument("--stage", type=int, choices=(0, 1, 2), default=2)
    parser.add_argument("--cases", type=int, default=64)
    parser.add_argument("--seed", type=int, default=42)
    parser.add_argument("--replay", type=int)
    parser.add_argument("--timeout", type=int, default=1200, help="seconds per compile or case")
    parser.add_argument("--emulator", default="qemu-ppc64")
    parser.add_argument("--sysroot", type=Path, help="optional rustc sysroot containing the target libraries")
    args = parser.parse_args()
    if not 0 <= args.seed <= contracts.MAX_INT or args.replay is not None and not 0 <= args.replay <= contracts.MAX_INT:
        parser.error("seed and replay input must fit unsigned 64-bit integers")
    if not 1 <= args.cases <= 100000 or not 1 <= args.timeout <= 3600:
        parser.error("choose 1..100000 cases and 1..3600 seconds")
    if any(name != "kernel" and not name.startswith("kernel.") for name in args.suites):
        parser.error("only kernel suites use the checked slice adapter")
    emulator = shutil.which(args.emulator)
    if not emulator:
        parser.error(f"missing PowerPC64 emulator: {args.emulator}")
    flags = [f"--target={TARGET}", "-C", "linker=rust-lld",
             "-C", "target-feature=+crt-static", "-C", "link-self-contained=yes"]
    if args.sysroot:
        if not (args.sysroot / "lib/rustlib" / TARGET / "lib").is_dir():
            parser.error(f"missing {TARGET} libraries under {args.sysroot}")
        flags.extend(["--sysroot", args.sysroot.resolve()])
    args.sdk_coverage = True
    contracts.BUILD.mkdir(exist_ok=True, parents=True)
    with contracts.run_directory() as tmp:
        root = Path(tmp)
        contracts.snapshot(root)
        try:
            suites = contracts.select(contracts.catalog(root)["suites"], args.suites or ["kernel"])
        except ValueError as exc:
            parser.error(str(exc))
        if not suites:
            parser.error("no kernel suites selected")
        print(f"Checking {len(suites)} suites on {TARGET} with stage {args.stage}", flush=True)
        result = contract_kernels.run(suites, args, contracts.invoke, root,
                                      rustc_flags=flags, runner=(Path(emulator).resolve(),))
    expected = len(contracts.trial_sequence(args.seed, args.cases, args.replay))
    passed = total = inputs = 0
    for suite in suites:
        if suite["error"]:
            sys.exit(suite["error"])
        for case in suite["cases"]:
            total += 1
            row = suite["results"][case]
            if row["passed"] and row.get("inputs") == expected:
                passed += 1
                inputs += expected
            else:
                print(suite["name"], case, "input", row.get("trial"), row.get("detail") or "incomplete trials")
    print(f"{passed}/{total} tests passed, {inputs} inputs in passing tests")
    print("Kernel lines {trial_lines}/{lines}, outcomes {trial_taken}/{branches}".format(**result["coverage"]))
    return int(passed != total or total == 0)


if __name__ == "__main__":
    sys.exit(main())
