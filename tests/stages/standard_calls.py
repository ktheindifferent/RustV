# SPDX-License-Identifier: GPL-3.0-only
"""Check callback shapes from the API and explicit library type arguments."""
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from module_examples import ROOT, STAGES, program

sys.path.insert(0, str(ROOT / "tools"))
from docs_api import arguments_after, split_args


def probes():
    for row in (ROOT / "bootstrap/standard.api").read_text(encoding="utf-8").splitlines():
        if row.startswith("#"):
            continue
        module, name, *types = row.split("\t")
        # Constructors store function values. Sorting, Lantern and native handlers
        # follow their own execution models.
        if module in {"core", "lantern", "engine", "native", "http"} or name[0].isupper():
            continue
        params = types[2:] if types[0].startswith("<") else types[1:]
        callbacks = {i: len(list(split_args(arguments_after(t)[0]))) for i, t in enumerate(params)
                     if t.startswith(("fn(", "mut fn("))}
        for bad, count in callbacks.items():
            args = ["0"] * len(params)
            for index, arity in callbacks.items():
                number = arity + int(index == bad)
                args[index] = "|" + ", ".join(f"x{i}" for i in range(number)) + "| 0"
            code = f"use std {module};\nfn probe() {{ {module}.{name}({', '.join(args)}); }}"
            yield code, f"callback must take {count} argument"


def reject(driver, path, code, fragment):
    path.write_text(code, encoding="utf-8")
    report = subprocess.run([driver, "check", "--fast", "--lib", path],
                            env=dict(os.environ, PATH=""), capture_output=True, text=True, timeout=15)
    assert report.returncode == 1 and fragment in report.stderr, (code, fragment, report.stderr)


cases = list(probes())
assert len(cases) >= 90
with TemporaryDirectory(prefix="RustV library generics ") as tmp:
    work = Path(tmp)
    source = work / "operations.rv"
    source.write_text("""
use std seq;
use std io;
use std task;
use std stats;
use std math;
use std json;

fn count(array<int, 3> items) -> int { array_len(items) }
fn scalar(f64 value) -> f64 { math.abs64(value) }
fn unique(list<int> items) -> list<int> { seq.unique(items) }
fn words(list<int> items) -> list<text> { seq.map(items, int_text) }
fn first(path name) -> result<bytes> {
    io.with_reader(name, |reader| io.read_exact(reader, 1))
}
fn cpu() -> int { task.cpu_count() }
fn average(list<f64> items) -> result<f64> { stats.mean(items) }
fn parse(text input) -> result<json.Value> { json.parse(input) }
""", encoding="utf-8")
    generated = work / "operations.rs"
    expected = None
    for stage in STAGES:
        subprocess.run([stage, "emit-module", source, "-o", generated], check=True)
        output = generated.read_text(encoding="utf-8")
        assert expected in (None, output), stage
        expected = output
        for module, name in [("math", "abs64"), ("seq", "unique"), ("stats", "mean"),
                             ("json", "parse")]:
            target = f"rustv_modules::{module}::rv_{name}"
            assert target in output and f"Box::pin({target}" not in output, (stage, target)
        for module, name in [("seq", "map"), ("io", "with_reader"), ("task", "cpu_count")]:
            target = f"rustv_modules::{module}::rv_{name}"
            assert f"Box::pin({target}" in output, (stage, target)
        reject(stage, work / "bad.rv", "use std seq; fn bad() { seq.maap(1); }",
               "unknown sequence operation seq.maap")
        for code, message in cases:
            reject(stage, work / "probe.rv", code, message)
        reject(stage, work / "bad.rv", "use std iter; fn bad() { iter.zip::<int>(1, 2); }",
               "iter.zip expects 2 type arguments, got 1")
        reject(stage, work / "bad.rv", "use std graph; fn bad() { graph.directed::<f32>([]); }",
               "expected a totally ordered type, found `f32`")
        reject(stage, work / "bad.rv", "use std seq as s; fn bad() { let op = s.map::<int>; }",
               "seq.map expects 2 type arguments, got 1")
        reject(stage, work / "bad.rv", "use std seq; fn bad() { let op = seq.unique::<f32>; }",
               "expected a totally ordered type, found `f32`")
        reject(stage, work / "bad.rv", """use std task;
fn retrieve() -> result<int> {
    task.retry(2, 0, 0, |attempt| {
        let bad: text = attempt;
        ok(4)
    })
}
""", "expected `text`, found `int`")
    program(work, ROOT / "tests/programs/runtime/standard_calls.rv", "library arguments ok\n")
print(f"Checked {len(cases)} callback slots and explicit arguments on generic library calls")
