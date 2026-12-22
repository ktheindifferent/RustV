# SPDX-License-Identifier: GPL-3.0-only
"""Compare warmed stamped file searches across SDKs, including a late split match."""
import argparse
from pathlib import Path
import statistics
import subprocess
import tempfile

SOURCE = r'''
use std fs;
use std time;
fn main() -> result<unit> {
    let file = path("input");
    let stamp = fs.file_stamp(file)?;
    for needle in [hex"ff", hex"ffff", b"successfully arrived", b"aaaaaaaaaaaaaaaaax"] {
        let start = time.monotonic_ms();
        let found = fs.find_stamped(file, stamp, needle)?;
        let elapsed = time.monotonic_ms() - start;
        print(f"{elapsed} {option_unwrap_or(found, ~0)}");
    }
    ok(())
}
'''


def measure(program, expected):
    output = subprocess.check_output([program], cwd=program.parent, text=True, timeout=180)
    result = []
    for line, position in zip(output.splitlines(), expected, strict=True):
        elapsed, index = map(int, line.split())
        if index != position:
            raise ValueError(f"{program.name} found {index} instead of {position}")
        if not elapsed:
            raise ValueError("Insufficient timer resolution. Increase --mib.")
        result.append(elapsed)
    return result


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
        source = folder / "search.rv"
        source.write_text(SOURCE, encoding="utf-8")
        size = args.mib * 1024 * 1024
        with (folder / "input").open("wb") as stream:
            block = b"aaaaaaaaaaaaaaaaaa arrival time " * 2048
            assert len(block) == 65536
            for _ in range(size // len(block)):
                stream.write(block)
            stream.seek(size - 8)
            stream.write(b"successfully arrived\xff\xff")
        expected = (size + 12, size + 12, size - 8, 2**64 - 1)
        programs = []
        for i, driver in enumerate(args.drivers):
            program = folder / f"search{i}{driver.suffix}"
            subprocess.run([driver.resolve(), "build", source, "-o", program], check=True, timeout=180)
            measure(program, expected)
            programs.append((driver, program, []))
        for i in range(args.rounds):
            split = i % len(programs)
            for _, program, times in programs[split:] + programs[:split]:
                times.append(measure(program, expected))
        print(f"{args.mib} MiB, {args.rounds} runs, median ms for 1 byte, 2 bytes, split text, absent")
        for driver, _, times in programs:
            print(driver, *(statistics.median(series) for series in zip(*times)))


if __name__ == "__main__":
    main()
