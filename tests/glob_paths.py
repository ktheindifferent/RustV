# SPDX-License-Identifier: GPL-3.0-only
"""Exercise the two glob dialects through public RustV calls."""
from itertools import product
from pathlib import Path
import os
import random
import subprocess
import sys
import tempfile

from module_examples import STAGES, SUFFIX

CLIENT = r'''
use std glob;
use std io;
use std task;
use std fs;

fn files(text pattern) -> result<text> {
    let cursor = match glob.open(pattern) {
        ok(handle) { handle }
        err(reason) { return ok(f"open {reason}"); }
    };
    let alias = cursor;
    let mut entries = list<path>();
    let mut output = list<text>();
    let mut failed = false;
    loop {
        let handle = if list_len(output) % 2 == 0 { cursor } else { alias };
        match glob.next(handle) {
            ok(item) {
                let some(name) = item else { break; };
                push(entries, name);
                push(output, match path_text(name) {
                    ok(label) { label }
                    err(reason) { "<native>" }
                });
            }
            err(reason) {
                push(output, "<error>");
                failed = true;
            }
        }
        if list_len(output) > 100 { return err("cursor did not advance"); }
    }
    if let some(name) = glob.next(alias)? { return err("cursor restarted"); }
    match glob.paths(pattern) {
        ok(found) {
            if failed || found != entries { return err("different results"); }
        }
        err(reason) { if !failed { return err(reason); } }
    }
    ok(text_join(output, "|"))
}

fn shared() -> result<unit> {
    let reader = glob.open("late/*.rv")?;
    if !fs.create_text(path("late/a.rv"), "")? { return err("test collision"); }
    if !fs.create_text(path("late/b.rv"), "")? { return err("test collision"); }
    let found = task.map_limit([0, 1, 2, 3], 4, |i| glob.next(reader))?;
    let mut names = list<path>();
    for item in found {
        if let some(name) = item? { push(names, name); }
    }
    list_sort(names);
    if names != glob.paths("late/*.rv")? || list_len(names) != 2 { return err("shared cursor"); }
    fs.remove_file(path("late/a.rv"))?;
    fs.remove_file(path("late/b.rv"))?;
    ok(())
}

fn main() -> result<unit> {
    shared()?;
    while let some(line) = io.read_line()? {
        let pair = text_split(line, "\t");
        if list_len(pair) == 1 { print(files(line)?); continue; }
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


def walks(root):
    tree = root / "tree"
    (tree / "dir/sub").mkdir(parents=True)
    (root / "late").mkdir()
    for name in [".env", "A", "]", "dir/aa", "dir/sub/end.rv", "dir/β.rv", "test.rv", "ζ"]:
        (tree / name).touch()
    rows = [".env", "A", "]", "dir", "test.rv", "ζ"]
    deep = ["dir/aa", "dir/sub", "dir/sub/end.rv", "dir/β.rv"]
    cases = [
        ("", []), (".", ["."]), ("tree/", ["tree"]), ("tree/missing", []),
        ("tree/*", rows), ("./tree/*", rows), ("tree/*/", ["dir"]),
        ("tree/*.*", [".env", "test.rv"]), ("tree/.*", ["..", ".", ".env"]),
        ("tree/.[.]", [".."]), ("tree/dir/./sub", ["dir/./sub"]),
        ("tree/dir/sub/end.rv/", []), ("tree/dir/*/..", ["dir/sub/.."]),
        ("tree/dir//sub", ["dir/sub"]), ("tree/dir//", ["dir/"]),
        ("tree/**", ["dir", "dir/sub"]), ("tree/**/**/", ["dir", "dir/sub"]),
        ("tree/**/*", rows[:4] + deep + rows[4:]),
        ("tree/**/dir", ["dir"]), ("tree/**/β.rv", ["dir/β.rv"]),
        ("tree/**/sub/*", ["dir/sub/end.rv"]),
        ("tree/**/*.rv", ["dir/sub/end.rv", "dir/β.rv", "test.rv"]),
        ("tree/[!A]", ["]", "ζ"]), ("tree/[A-ζ]", ["A", "]", "ζ"]),
        ("tree/[z-a]", []), ("tree/[]]", ["]"]), ("tree/[!]]", ["A", "ζ"]),
        ("tree/?", ["A", "]", "ζ"]), ("tree/??", []),
        ("tree/**/?.rv", ["dir/β.rv"]), ("tree/*?*s?.rv", ["test.rv"]),
    ]
    result = []
    for pattern, names in cases:
        prefix = "tree/" if pattern not in ("", ".", "tree/") else ""
        result.append((pattern, "|".join((prefix + p).replace("/", os.sep) for p in names)))
    result.append((str(tree / "dir/*.rv"), str(tree / "dir/β.rv")))
    if os.name == "nt":
        result.append((r"tree\**\test.rv", r"tree\test.rv"))
    else:
        (root / "links").mkdir()
        (root / "links/live").symlink_to(tree / "dir")
        (root / "links/dead").symlink_to("missing")
        suffix = ""
        if sys.platform.startswith("linux"):
            native = root / "links" / os.fsdecode(b"\xff")
            native.mkdir()
            (native / "ok.rv").touch()
            suffix = "|<native>"
        result.extend([
            ("/", "/"), ("links/dead", "links/dead"), ("links/dead/", ""),
            ("links/*", "links/dead|links/live"), ("links/**", "links/live|links/live/sub" + suffix),
            ("links/**/*.rv", "links/live/sub/end.rv|links/live/β.rv" + suffix),
        ])
        if os.geteuid() != 0:
            (root / "locked/a").mkdir(parents=True, mode=0)
            (root / "locked/b").mkdir()
            (root / "locked/b/readable").touch()
            if not os.access(root / "locked/a", os.R_OK):
                result.append(("locked/*/*", "<error>|locked/b/readable"))
    invalid = "invalid range pattern"
    component = "recursive wildcards must form a single path component"
    for pattern, pos, message in [
        ("[!]", 0, invalid), ("foo/[]", 4, invalid), ("é/β[", 3, invalid),
        ("x/a[a/b]", 1, invalid), ("x/a**", 2, component), ("é/**b", 4, component),
        ("β/***", 4, "wildcards are either regular `*` or recursive `**`"),
    ]:
        result.append((pattern, f"open Pattern syntax error near position {pos}: {message}"))
    return result


def test(folder):
    source = folder / "patterns.rv"
    program = folder / ("patterns" + SUFFIX)
    source.write_text(CLIENT, encoding="utf-8")
    cases = list(filters())
    data = "".join(f"{p}\t{v}\n" for p, v in cases)
    results = [str(int(expected(p, v))) for p, v in cases]
    paths = walks(folder)
    data += "".join(pattern + "\n" for pattern, _ in paths)
    results.extend(value for _, value in paths)
    for driver in STAGES:
        subprocess.run([driver, "build", source, "-o", program], check=True, timeout=180)
        output = subprocess.check_output([program], cwd=folder, input=data, encoding="utf-8", timeout=60)
        for case, want, actual in zip(cases + paths, results, output.splitlines(), strict=True):
            assert want == actual, (driver.name, case, want, actual)
        print(driver.name, len(cases), "filters and", len(paths), "filesystem globs passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        test(Path(tmp).resolve())
