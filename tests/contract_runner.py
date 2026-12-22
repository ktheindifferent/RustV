# SPDX-License-Identifier: GPL-3.0-only
"""Exercise contract discovery, failed runs and single-input replay."""
from argparse import Namespace
from io import BytesIO
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import contracts

report = contracts.catalog()
assert report["stdlib"] and report["compiler"]
assert not [name for name in report["missing"] if name.startswith("compiler.")], report["missing"]
assert len(contracts.select(report["suites"], ["stdlib.bytes"])[0]["calls"]) == 35
assert len(contracts.select(report["suites"], ["compiler.inference", "compiler.inference"])) == 1
for bad in [["--cases", "0"], ["--cases", "100001"], ["--replay", "-1"],
            ["--seed", str(1 << 64)], ["--timeout", "0"], ["../stdlib"], ["--strict", "compiler"]]:
    proc = subprocess.run([sys.executable, contracts.__file__, "--list", *bad],
                          capture_output=True, timeout=30)
    assert proc.returncode == 2 and b"error:" in proc.stderr, proc

results, detail = contracts.read_results(BytesIO(b"RustV trial 1\nok  test_a\nRustV trial 2\ninterrupted\n"))
assert results["test_a"]["passed"] and "Last input 2" in detail and "interrupted" in detail
contracts.BUILD.mkdir(exist_ok=True, parents=True)
with tempfile.TemporaryDirectory(dir=contracts.BUILD) as directory:
    work = Path(directory)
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
            if replay is None:
                assert row["test_first"]["trial"] == row["test_second"]["trial"] == str(contracts.MAX_INT)
    source.write_text("fn test_broken( {", encoding="utf-8")
    contracts.run_batch([suite], options)
    assert suite["error"] and not suite["passed"], suite
print("Contract discovery, invalid inputs, isolation, replay and incomplete runs passed")
