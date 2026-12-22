# SPDX-License-Identifier: GPL-3.0-only
"""Exercise the two glob dialects through public RustV calls."""
from itertools import product
from pathlib import Path
import random
import subprocess
import tempfile

from module_examples import STAGES, SUFFIX

CLIENT = r'''
use std glob;
use std io;

fn main() -> result<unit> {
    while let some(line) = io.read_line()? {
        let pair = text_split(line, "\t");
        print(if glob.matches_segments(path: pair[1], pattern: pair[0]) { "1" } else { "0" });
    }
    ok(())
}
'''


def matches(pattern, value, star, one):
    # Track every possible end position without backtracking.
    ends = {0}
    for atom in pattern:
        if not ends:
            break
        if atom == star:
            ends = set(range(min(ends), len(value) + 1))
        else:
            ends = {i + 1 for i in ends if i < len(value) and one(atom, value[i])}
    return len(value) in ends


def expected(pattern, name):
    def segment(p, v):
        return matches(p.encode(), v.encode(), ord("*"), lambda a, b: a == ord("?") or a == b)

    if "/" not in pattern:
        return any(segment(pattern, part) for part in name.split("/"))
    return matches(pattern.split("/"), name.split("/"), "**", segment)


def filters():
    def words(chars):
        return ["".join(xs) for n in range(4) for xs in product(chars, repeat=n)]

    yield from product(words("a?*/"), words("a/é"))
    yield "src/**/*.rv", "src/main.rv"
    yield "src/**/**/x/*?*.rv", "src/d/x/y/x/👋.rv"
    yield "a/*/b", "a//b"
    yield "??", "é"
    yield "?", "é"
    yield "[ab]", "a"
    yield "x*" * 60 + "y", "x" * 150
    rng = random.Random(242)
    for _ in range(1500):
        yield ("".join(rng.choices("a*/?a**.[/]β", k=rng.randrange(24))),
               "".join(rng.choices("a/a/a.b?/β", k=rng.randrange(18))))


def test(folder):
    source = folder / "patterns.rv"
    program = folder / ("patterns" + SUFFIX)
    source.write_text(CLIENT, encoding="utf-8")
    cases = list(filters())
    data = "".join(f"{p}\t{v}\n" for p, v in cases)
    results = [str(int(expected(p, v))) for p, v in cases]
    for driver in STAGES:
        subprocess.run([driver, "build", source, "-o", program], check=True, timeout=180)
        output = subprocess.check_output([program], input=data, encoding="utf-8", timeout=60)
        for case, want, actual in zip(cases, results, output.splitlines(), strict=True):
            assert want == actual, (driver.name, case, want, actual)
        print(driver.name, len(cases), "in-memory glob cases passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        test(Path(tmp).resolve())
