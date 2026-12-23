# SPDX-License-Identifier: GPL-3.0-only
"""Exercise contract discovery, failed runs and single-input replay."""
from argparse import Namespace
from io import BytesIO
import json
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import contracts
import contract_coverage

report = contracts.catalog()
assert report["stdlib"] and report["compiler"]
assert not [name for name in report["missing"] if name.startswith("compiler.")], report["missing"]
assert len(contracts.select(report["suites"], ["stdlib.bytes"])[0]["calls"]) == 35
assert len(contracts.select(report["suites"], ["compiler.inference", "compiler.inference"])) == 1
for bad in [["--cases", "0"], ["--cases", "100001"], ["--replay", "-1"], ["--measure-stdlib"],
            ["--seed", str(1 << 64)], ["--timeout", "0"], ["../stdlib"], ["--strict", "compiler"]]:
    proc = subprocess.run([sys.executable, contracts.__file__, "--list", *bad],
                          capture_output=True, timeout=30)
    assert proc.returncode == 2 and b"error:" in proc.stderr, proc

results, detail = contracts.read_results(BytesIO(b"RustV trial 1\nok  test_a\nRustV trial 2\ninterrupted\n"))
assert results["test_a"]["passed"] and "Last input 2" in detail and "interrupted" in detail
results, detail = contracts.read_results(BytesIO(b"FAILED  test_a\nok  test_a\n"))
assert not results["test_a"]["passed"] and "Duplicate" in results["test_a"]["detail"]
incomplete = dict(cases=["test_a"])
contracts.record_results([incomplete], 0, {"test_a": dict(passed=True)}, "", complete=False)
assert not incomplete["passed"] and "Missing coverage" in incomplete["error"]

# Only probe the current output, including specialized scalar code. For
# boxed async functions the body runs when polled, after construction.
prelude = 'pub fn rv_identity(x: i32) -> i32 { x }\npub use self::__rustv_prelude::*;\n'
module = prelude + '''pub fn rv_identity(x: i32) -> i32 { x }
pub(crate) fn __scalar_rv_identity(x: i32) -> i32 { x }
pub async fn rv_size() -> usize { 0 }
pub fn rv_defer() -> TaskFuture<usize> { async move { 0 } }
pub fn rv_host() -> usize { 1 }
'''
names = {"identity": "example.identity", "size": "example.size", "defer": "core/example.rv/defer"}
probed = contract_coverage.instrument(module, names)
assert probed.startswith(prelude) and probed.endswith('pub fn rv_host() -> usize { 1 }\n')
assert probed.count('RustV measured example.identity') == 2
assert probed.count('RustV measured example.size') == 1
assert "async move { { static SEEN" in probed and 'RustV measured core/example.rv/defer' in probed
try:
    contract_coverage.instrument(module, {"absent": "example.absent"})
except ValueError as error:
    assert "example.absent" in str(error)
else:
    raise AssertionError("accepted a missing generated function")
measured = contract_coverage.Measurement(None)
measured.public = {"example.size", "example.identity"}
measured.helpers = {"core/example.rv/defer"}
log = BytesIO(b"RustV trial 7\nRustV measured example.size\nRustV measured example.size\n"
              b"RustV measured core/example.rv/defer\nproblem\nFAILED  test_size\n")
results, detail = contracts.read_results(log, measured)
assert results["test_size"]["trial"] == "7" and results["test_size"]["detail"] == "problem\nFAILED  test_size"
assert measured.report() == dict(public=2, executed=1, helpers=1, observed=1,
                                 missing=["example.identity"], untouched=[], source_only=[])
measured.source_hits.update(["core/example.rv/defer", "example.identity", "core/extra.rv/f"])
measured.helpers.add("core/extra.rv/f")
assert measured.report()["source_only"] == ["core/extra.rv/f"]
assert measured.report()["executed"] == 1 and measured.report()["observed"] == 2
contracts.BUILD.mkdir(exist_ok=True, parents=True)
with tempfile.TemporaryDirectory(dir=contracts.BUILD) as directory:
    work = Path(directory)
    for module in contracts.FRAGMENTS:
        src = (ROOT / "core" / f"{module}.rv").read_text(encoding="utf-8").splitlines()
        excerpt = contracts.companion(module, work).read_text(encoding="utf-8").splitlines()
        assert len(src) == len(excerpt) and any(excerpt)
        assert all(not line or line == src[i] for i, line in enumerate(excerpt))
        assert all(not line.startswith("host fn ") for line in excerpt)
    for module, fixture in contracts.HOST_MODULES.items():
        original = (ROOT / "core" / f"{module}.rv").read_text(encoding="utf-8")
        adapted = contracts.companion(module, work).read_text(encoding="utf-8")
        assert adapted != original and adapted.replace("use local host;", "use host;") == original
        assert (ROOT / "tests/contracts" / fixture).is_file()
    dest = work / "report.json"
    command = [sys.executable, contracts.__file__, "--list", "--report", dest]
    saved = subprocess.run(command, capture_output=True, timeout=30, check=True)
    data = json.loads(dest.read_text(encoding="utf-8"))
    assert data["version"] == (ROOT / "VERSION").read_text().strip()
    assert data["started"].endswith("+00:00") and data["suites"] == report["suites"]
    assert b"compiler functions" in saved.stdout
    for existing in (dest, work / "link"):
        if existing != dest:
            existing.symlink_to(dest)
        refused = subprocess.run(command[:-1] + [existing], capture_output=True, timeout=30)
        assert refused.returncode == 2 and b"new file" in refused.stderr, refused
        assert json.loads(dest.read_text(encoding="utf-8")) == data
    source = work / "probe.rv"
    source.write_text('''use std test;
fn test_first() -> result<unit> {
    trials(|n| {
        test.expect(n != MAX_INT, "maximum input");
        ok(())
    })
}
fn test_second() -> result<unit> {
    trials(|n| if n == MAX_INT { err("returned reason") } else { ok(()) })
}
fn test_third() -> bool { true }
''', encoding="utf-8")
    suite = dict(name="language.probe", source=source, cases=["test_first", "test_second", "test_third"])
    options = Namespace(stage=1, seed=0, cases=1, replay=None, timeout=90)
    for replay in [None, contracts.MAX_INT, 7]:
        options.replay = replay
        contracts.run_batch([suite], options)
        assert not suite["error"] and suite["passed"] == (replay == 7), suite
        row = suite["results"]
        assert row["test_third"]["passed"]
        if replay != 7:
            assert "maximum input" in row["test_first"]["detail"], row
            assert "returned reason" in row["test_second"]["detail"], row
            assert row["test_first"]["trial"] == row["test_second"]["trial"] == str(contracts.MAX_INT)
    # New cases arriving between discovery and execution only affect
    # the next snapshot. Exercise the drift diagnostics separately.
    first = work / "first"
    frozen = work / "frozen"
    contracts.snapshot(first)
    suite["source"] = "tests/contracts/language/probe.rv"
    source = first / suite["source"]
    source.write_text("fn test_original() -> bool { true }", encoding="utf-8")
    contracts.snapshot(frozen, first)
    suite = contracts.select(contracts.catalog(frozen)["suites"], ["language.probe"])[0]
    source.write_text("fn test_replaced() -> bool { true }", encoding="utf-8")
    contracts.run_batch([suite], options, root=frozen)
    assert suite["passed"] and list(suite["results"]) == ["test_original"], suite
    contracts.run_batch([suite], options, root=first)
    assert not suite["passed"] and "Missing results: test_original" in suite["error"], suite
    assert "Unexpected results: test_replaced" in suite["error"], suite
    source.write_text("fn test_broken( {", encoding="utf-8")
    contracts.run_batch([suite], options, root=first)
    assert suite["error"] and not suite["passed"], suite
print("Contract discovery, invalid inputs, isolation, replay and incomplete runs passed")
