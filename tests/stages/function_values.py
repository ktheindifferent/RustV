# SPDX-License-Identifier: GPL-3.0-only
"""Stored functions work across value boundaries without borrowing the caller."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from module_examples import ROOT, STAGES, SUFFIX, program


with TemporaryDirectory(prefix="RustV functions ") as folder:
    work = Path(folder)
    source = ROOT / "tests/programs/language/function_values.rv"
    program(work, source, "42 start increment 7\n")
    program(work, ROOT / "tests/programs/language/nested_callbacks.rv", "nested callbacks\n")
    sample = work / "main.rv"
    # The native entry point has a separate asynchronous callback ABI.
    # Instantiate direct and mutual recursion in a synchronous Rust host.
    sample.write_text("""fn total(int n, fn(int) -> int f) -> int {
    if n == 0 { return 0; }
    f(n) + total(n-1,f)
}
fn left(int n, mut fn(int,int) -> int visit) -> int {
    if n == 0 { return visit(0,1); }
    right(n-1,visit) + visit(n,2)
}
fn right(int n, mut fn(int,int) -> int visit) -> int {
    left(n,visit)
}
fn count(int n, fn() -> int unit_value) -> int {
    if n == 0 { return unit_value(); }
    count(n-1,unit_value) + 1
}
""", encoding="utf-8")
    host = work / "recursive.rs"
    emitted = []
    for stage in STAGES:
        subprocess.run([stage, "emit-sync", sample, "-o", host], check=True, timeout=45)
        emitted.append(host.read_bytes())
    assert len(set(emitted)) == 1
    with host.open("a", encoding="utf-8") as file:
        file.write("""\nfn main() {
    let factor = 3;
    assert_eq!(rustv::rv_total(9, |n| n * factor), 135);
    let mut seen = Vec::new();
    assert_eq!(rustv::rv_left(5, |n, step| { seen.push(n); step }), 11);
    assert_eq!(seen, vec![0, 1, 2, 3, 4, 5]);
    assert_eq!(rustv::rv_count(11, || factor), 14);
}
""")
    app = work / ("recursive" + SUFFIX)
    subprocess.run(["rustc", "--edition=2021", "-A", "warnings", host, "-o", app],
                   check=True, timeout=120)
    subprocess.run([app], check=True, timeout=30)
    with sample.open("a", encoding="utf-8") as file:
        file.write("""
fn via(mut fn(int,int) -> int visit, int n = 3) -> int {
    if n == 0 { return visit(0,1); }
    via(n: n-1,visit: visit) + visit(n,2)
}
fn main() {
    let factor = 3;
    let mut seen = list<int>();
    let answer = left(5,|n,step| { push(seen,n); step });
    let again = via(|n,step| { push(seen,n); step });
    if seen != [0,1,2,3,4,5,0,1,2,3] { print("callback order"); }
    let sum = total(9,|n| n*factor);
    let times = count(11,|| factor);
    print(f"{sum} {answer} {again} {times}");
}
""")
    program(work, sample, "135 11 7 14\n", fallible=False)

    # An interpolated field closes with @}. A later declaration is not
    # part of the callback graph for the function containing that field.
    bounds = work / "bounds.rv"
    bounds.write_text("""\nfn report(mut int n, fn(int) -> int step) -> text {
    n += 1;
    f"value {step(n)}"
}
fn later(int n, fn(int) -> int step) -> text {
    report(n,step)
}
fn walk(mut int n, fn(int) -> int step, int extra = 2) -> int {
    if n == 0 { return step(extra); }
    n -= 1;
    walk(n,step)
}
fn visit(mut int n, mut fn(int) -> int step) -> int {
    if n == 0 { return step(n); }
    n -= 1;
    visit(n,step)
}
fn collect<T>(mut int n, T value, mut fn(T) -> T change, fn(T) -> T read, int end = 1) -> T {
    if n == end { return read(value); }
    n -= 1;
    collect(n,change(value),change,read)
}\n""", encoding="utf-8")
    emissions = []
    for stage in STAGES:
        subprocess.run([stage, "emit-module", bounds, "-o", host], check=True, timeout=60)
        emissions.append(host.read_text(encoding="utf-8"))
    assert len(set(emissions)) == 1
    module = emissions[0]
    assert "__relay_rv_report" not in module and "__relay_rv_later" not in module
    assert "fn rv_walk(p_n: u64," in module and "fn rv_visit(p_n: u64,mut p_step:" in module
    assert "fn __relay_rv_walk(p_n: u64," in module
    assert "fn __relay_rv_visit(mut p_n: u64," in module
    assert "fn __relay___defaults_rv_walk(mut p_n: u64," in module
    assert "fn __relay___defaults_rv_collect<" in module and "__arg_4: Option<u64>" in module
    assert "__relay___defaults_rv_collect::<rv_T>(" in module
    with bounds.open("a", encoding="utf-8") as file:
        file.write("""
fn main() {
    let label = later(6,|n| n*2);
    let value = walk(7,|n| n+3);
    let mut count = 0;
    let zero = visit(5,|n| { count += 1; n });
    let mut changes = 0;
    let result = collect(5,7,|n| { changes += 1; n+3 },|n| n*2);
    if changes != 4 || result != 38 { print("wrong recursive default or callback capture"); }
    print(f"{label} {value} {zero} {count}");
}
""")
    program(work, bounds, "value 14 5 0 1\n", fallible=False)

    funcs = work / "helpers.rv"
    funcs.write_text("""module numbers;
pub fn plus(int n) -> fn(int) -> int { |v| v + n }
pub fn neg(bool value) -> bool { !value }
""", encoding="utf-8")
    sample.write_text("""use local numbers as math;
use std seq;
use std option;
fn apply(int n, fn(int) -> int f) -> int { f(n) }
fn make(int n) -> fn(int) -> int { print("function"); math.plus(n) }
fn read() -> int { print("argument"); 6 }
fn main() {
    let invert = math.neg;
    let xs = seq.map([1, 2, 3], math.plus(10));
    let yes = invert(false);
    let plus = math.plus(4);
    let selected = apply(5, option.unwrap_or_else(some(plus), || plus));
    if selected != 9 { print("optional callback failed"); }
    let total = apply(f: make(3), n: read());
    print(f"{xs[1]} {yes} {total}");
    let report: fn(int) -> unit = |n| { print(f"job {n}"); };
    spawn report(total);
}
""", encoding="utf-8")
    formatted = work / "fmt" / "main.rv"
    formatted.parent.mkdir()
    for stage in STAGES:
        text = subprocess.check_output([stage, "fmt", "--stdout", source], text=True)
        formatted.write_text(text, encoding="utf-8")
        assert subprocess.check_output([stage, "fmt", "--stdout", formatted], text=True) == text
        subprocess.run([stage, "check", formatted], check=True)
        app = work / "functions"
        subprocess.run([stage, "build", sample, funcs, "-o", app], check=True)
        assert subprocess.check_output([app], text=True) == "function\nargument\n12 true 9\njob 9\n"
    for fragment, error in [
        ("fn run(fn(fn() -> int) -> int op) {} fn wrong(fn(text) -> int f) -> int { f(\"x\") } "
         "fn bad() { run(wrong); }", "expected `fn() -> int`, found `fn(text) -> int`"),
        ("fn bad(fn() -> int f) -> fn() -> int { || f() }", "cannot capture borrowed callback f"),
        ("fn bad() { let mut n = 3; let f = || { n += 1; n }; }", "cannot modify immutable binding n"),
        ("fn bad() { let f: fn(int) -> int = |x| x; f(); }", "1 argument"),
        ("fn bad() -> fn(int) -> int { |x| missing }", "unknown value missing"),
        ("fn bad() -> fn(int) int { |x| x }", "expected -, got int"),
        ("fn bad() -> fn(int) -> int { |x| true }", "expected `int`, found `bool`"),
    ]:
        sample.write_text(fragment + "\nfn main() {}", encoding="utf-8")
        errors = []
        for stage in STAGES:
            result = subprocess.run([stage, "check", sample], text=True, capture_output=True, timeout=60)
            assert result.returncode and error in result.stderr and "main.rv:1:" in result.stderr, (fragment, result)
            errors.append(result.stderr)
        assert len(set(errors)) == 1, errors
    print("Stored functions, returned closures, snapshots, higher-order calls and diagnostics passed")
