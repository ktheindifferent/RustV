# SPDX-License-Identifier: GPL-3.0-only
"""Compare SDK file digest throughput on identical inputs with warm file caches."""
import argparse
import hashlib
from pathlib import Path
import random
import statistics
import subprocess
import tempfile

SOURCE = r'''
use std fs;
use std time;
fn main() -> result<unit> {
    let start = time.monotonic_ms();
    let file = fs.digest(path("input"))?;
    let elapsed = time.monotonic_ms() - start;
    print(f"{elapsed} {file.size} {file.sha1}");
    ok(())
}
'''


def measure(driver, program, size, expected):
    output = subprocess.check_output([program], cwd=program.parent, text=True, timeout=180)
    elapsed, length, digest = output.split()
    if int(length) != size or digest != expected:
        raise ValueError(f"{driver} returned incorrect file digest")
    if not int(elapsed):
        raise ValueError("Insufficient timer resolution. Increase --mib.")
    return size * 1000 / (1024 * 1024 * int(elapsed))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("drivers", nargs="+", type=Path)
    parser.add_argument("--mib", type=int, default=32)
    parser.add_argument("--rounds", type=int, default=5)
    args = parser.parse_args()
    if args.mib < 1 or args.rounds < 1:
        parser.error("Use a positive size and round count")
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp).resolve()
        source = folder / "file.rv"
        source.write_text(SOURCE)
        rand = random.Random(160)
        digest = hashlib.sha1()
        with (folder / "input").open("wb") as stream:
            for _ in range(args.mib):
                part = rand.randbytes(1024 * 1024)
                stream.write(part)
                digest.update(part)
        inputs = args.mib * 1024 * 1024, digest.hexdigest()
        programs = []
        for i, driver in enumerate(args.drivers):
            program = folder / f"probe{i}{driver.suffix}"
            subprocess.run([driver.resolve(), "build", source, "-o", program], check=True, timeout=180)
            measure(driver, program, *inputs)
            programs.append((driver, program, []))
        for i in range(args.rounds):
            offset = i % len(programs)
            for driver, program, rates in programs[offset:] + programs[:offset]:
                rates.append(measure(driver, program, *inputs))
        for driver, _, rates in programs:
            print(f"{driver}  {args.mib} MiB  {statistics.median(rates):.1f} MiB/s median "
                  f"({min(rates):.1f} to {max(rates):.1f})")


if __name__ == "__main__":
    main()
