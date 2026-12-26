# SPDX-License-Identifier: GPL-3.0-only
"""Independent finite-domain oracle and witnesses before any host compilation."""
from itertools import product
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from module_examples import ROOT, STAGES, program


def check(work, source, witness=None):
    path = work / "input.rv"
    path.write_text(source, encoding="utf-8")
    outcomes = []
    for stage in STAGES:
        output = work / "out.rs"
        run = subprocess.run([stage, "emit-module", path, "-o", output], text=True,
                             capture_output=True, timeout=20)
        if witness is None:
            assert run.returncode == 0, (stage, source, run.stderr)
            outcomes.append(output.read_bytes())
        else:
            expected = f":2:5: error[E0004]: pattern `{witness}` not covered"
            assert run.returncode != 0 and expected in run.stderr, (stage, source, expected, run.stderr)
            outcomes.append(run.stderr)
    assert len(set(outcomes)) == 1, (source, outcomes)


def function(kind, arms, extra=""):
    return f"fn pick({kind} subject) -> int {{\n    match subject {{ {arms} }}\n}}\n{extra}"


with TemporaryDirectory(prefix="RustV match ") as directory:
    work = Path(directory)
    program(work, ROOT / "tests/programs/language/pattern_coverage.rv", "3 4\n4 10 11\n")
    for kind, cases, missing, extra in [
        ("(bool, bool)", "(true, _) { 1 } (false, true) { 2 }", "(false, false)", ""),
        ("(bool, bool)", "(true, _) { 1 } (false, true) { 2 } (false, false) if true { 0 }",
         "(false, false)", ""),
        ("option<(bool, bool)>", "none() { 0 } some((true, _)) { 1 } some((false, false)) { 2 }",
         "some((false, true))", ""),
        ("(int, bool)", "(0..9, _) { 1 } (10..=18446744073709551615, _) { 2 } (_, false) { 3 }",
         "(9, true)", ""),
        ("(i8, bool)", "(-128i8..-1i8, _) { 1 } (0i8..=127i8, _) { 2 } (_, true) { 3 }",
         "(-1i8, false)", ""),
        ("(u16, bool)", "(0u16..65535u16, _) { 1 } (_, false) { 2 }",
         "(65535u16, true)", ""),
        ("(i64, bool)", "(-9223372036854775808i64..0i64, _) { 1 } (1i64..=9223372036854775807i64, _) { 2 }",
         "(0i64, _)", ""),
        ("(int, bool)", "(0..18446744073709551615, _) { 1 } (_, true) { 2 }",
         "(18446744073709551615, false)", ""),
        ("(i64, bool)", "(-9223372036854775807i64..=9223372036854775807i64, _) { 1 } (_, true) { 2 }",
         "(-9223372036854775808i64, false)", ""),
        ("(text, bool)", '("", _) { 1 } ("!", _) { 2 } ("!!", true) { 3 } (_, true) { 4 }',
         '("!!!", false)', ""),
        ("(list<int>, bool)", "([], _) { 1 } ([_], _) { 2 } ([_, _, ..], false) { 3 }",
         "([_, _], true)", ""),
        ("(list<int>, bool)", "([], _) { 1 } ([_, ..], true) { 2 }", "([_], false)", ""),
        ("(text, bool)", '("", false) { 1 } (_, true) { 2 }', '("!", false)', ""),
        ("Flag", "Flag::{open: true, ..} { 1 } Flag::{open: false, enabled: true} { 2 }",
         "Flag::{enabled: false, open: false}", "struct Flag(bool open, bool enabled);"),
        ("Job", "Job::Quit { 0 } Job::Read(true, _) { 1 } Job::Read(false, false) { 2 }",
         "Job::Read(false, true)", "enum Job { Quit, Read(bool, bool) }"),
        ("(option<bool>, bool)", "(some(_), _) { 1 } (_, true) { 2 }",
         "(none(), false)", ""),
        ("(result<bool>, bool)", "(ok(_), _) { 1 } (_, false) { 2 }",
         "(err(_), true)", ""),
        ("(result<bool>, bool)", "(err(_), _) { 1 } (ok(false), _) { 2 } (_, true) { 3 }",
         "(ok(true), false)", ""),
        ("(Job, bool)", "(Job::Send(_), _) { 1 } (_, false) { 2 }", "(Job::Quit, true)",
         "enum Job { Quit, Send(text) }"),
        ("(Job, bool)", "(Job::Quit, _) { 1 } (_, true) { 2 }", "(Job::Send(_), false)",
         "enum Job { Quit, Send(text) }"),
        ("(option<result<bool>>, bool)", "(none(), _) { 1 } (some(ok(_)), _) { 2 } "
         "(some(err(true)), _) { 3 } (_, false) { 4 }", "(some(err(false)), true)", ""),
        ("(Job, bool)", "(Job::Quit, _) { 1 } (Job::Send((true, _)), _) { 2 } (_, true) { 3 }",
         "(Job::Send((false, _)), false)", "enum Job { Quit, Send((bool, bool)) }"),
    ]:
        check(work, function(kind, cases, extra), missing)

    # Enumerate all nonempty subsets of the three-bit truth table.
    values = [f"({', '.join(bits)})" for bits in product(("false", "true"), repeat=3)]
    for mask in range(1, 256):
        arms = " ".join(f"{v} {{ {i} }}" for i, v in enumerate(values) if mask & (1 << i))
        missing = next((v for i, v in enumerate(values) if not mask & (1 << i)), None)
        check(work, function("(bool, bool, bool)", arms), missing)
    # A huge product with short-circuiting rows must stay cheap to check.
    width = 38
    arms = []
    for i in range(width):
        pattern = ["_"] * width
        pattern[i] = "true"
        arms.append(f"({', '.join(pattern)}) {{ {i} }}")
    check(work, function("(" + ", ".join(["bool"] * width) + ")", " ".join(arms)),
          "(" + ", ".join(["false"] * width) + ")")
print("match coverage agrees on all three-bit truth tables and nested witnesses")
