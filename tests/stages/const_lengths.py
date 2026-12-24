# SPDX-License-Identifier: GPL-3.0-only
"""Const dimensions must agree across instantiations and execution targets."""
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from module_examples import ROOT, STAGES, program, run


def check(driver, source, *, ok=False):
    command = [driver, "check", "--fast", "--lib", "--json", source]
    result = subprocess.run(command, text=True, capture_output=True, timeout=90,
                            env=dict(os.environ, PATH=""))
    assert result.returncode == (0 if ok else 1), result
    data = json.loads(result.stdout)
    assert data["ok"] == ok, data
    return data["diagnostics"]


PAIR = "fn pair<const N>(array<int, N> left, array<int, N> right) -> int { N }\n"
BAD = [
    (PAIR + "fn use_it() { pair(array[0;3], array[1;4]); }", "expected array length 3, found 4"),
    (PAIR + "fn use_it() { pair::<3>(array[1;3], array[2;4]); }", "expected array length 3, found 4"),
    (PAIR + "fn use_it() { pair::<text>(array[0;3], array[1;3]); }", "constant int"),
    (PAIR + "fn use_it() { pair::<4294967296>(array[0;3], array[1;3]); }", "array length exceeds"),
    (PAIR + "fn use_it(int x) { pair::<x>(array[0;3], array[1;3]); }", "constant int"),
    (PAIR + "fn other(array<int, N> items) {}", "constant int"),
    ("fn bad<T>(array<int,T> xs) {}", "constant int"),
    # Declaration fuzz seed 20344765. Without a closing bracket the type
    # parser sees the interpolation marker before constant evaluation.
    ('fn bad() -> array<int, f"🙂{n}" {}', "an array length must be a constant int"),
    ("fn bad<const N, const M>(array<int,N> xs) {}", "only one const length"),
    ("struct Bad<const N: int>(int x);", "expected const N"),
    ("trait Bad<const N> { fn size(self) -> int; }", "const lengths require a function"),
    ("enum Bad<const N> { A }", "const lengths require a function"),
    ("type Bad<const N, const M> = array<int, N>;", "only one const length"),
    ("fn bad<const N>(N x) {}", "is an array length"),
    ("fn bad<const N>(array<int,N+1> xs) {}", "Arithmetic on generic lengths"),
    ("fn bad<const N>(array<int,N> xs) { let n = array[1; N+1]; }", "Arithmetic on generic lengths"),
    ("fn bad<const N>(array<int,N> xs) { let N = 1; }", "conflicts with a constant"),
    ("fn bad<const N>(array<int,N> xs) { N = 2; }", "cannot modify constant"),
    ("fn bad<const N>() -> int { N } fn other() { bad(); }", "cannot infer"),
    ("fn bad<const N>(array<int,N> xs) -> array<int,N> { array[1,2,3] }", "expected"),
    ("struct Buffer<const N>(array<int,N> data); fn bad() { let v: Buffer<3> = Buffer(array[1;4]); }",
     "expected array length 3, found 4"),
    ("struct Buffer<const N>(array<int,N> data); fn bad(Buffer<bool> x) {}", "constant int"),
    ("fn length<const N>(array<int,N> xs) -> int { N } "
     "fn bad() { let f: fn(array<int,4>) -> int = length::<3>; }", "expected array length 4, found 3"),
    ("fn id<T>(T x) -> T { x } fn bad() { id::<3>(5); }", "expected identifier"),
]

with TemporaryDirectory(prefix="RustV dimensions ") as folder:
    work = Path(folder)
    source = work / "input.rv"
    sample = ROOT / "tests/programs/language/const_lengths.rv"
    program(work, sample, "0 3 8 16 5\n", fallible=False)
    source.write_text(sample.read_text())
    for driver in STAGES:
        subprocess.run([driver, "fmt", source], check=True)
        assert source.read_bytes() == sample.read_bytes()
        check(driver, source, ok=True)

    for index, (program_text, message) in enumerate(BAD):
        source.write_text(program_text, encoding="utf-8")
        errors = [check(driver, source) for driver in STAGES]
        assert all(row == errors[0] for row in errors), (program_text, errors)
        issue = errors[0][0]
        assert message in issue["message"] and "@#" not in str(issue), (program_text, issue)
        if index < 2:
            loc = issue["location"]
            assert issue["code"] == "E0308" and loc["start"] == program_text.rindex("array[")
            for driver in STAGES:
                run_full = subprocess.run([driver, "check", "--lib", source], text=True,
                                          capture_output=True, timeout=90)
                expected = f"{source}:{loc['line']}:{loc['column']}: error[E0308]: {message}"
                assert run_full.returncode == 1 and expected in run_full.stderr, run_full

    # Resolve explicit arguments by the callee. Both methods use the
    # same spelling, but only one has a length slot.
    source.write_text("""struct Frame<T, const N>(array<T, N> data);
struct Other(int v);
impl<T, const N> Frame<T, N> {
    fn size<const M>(self, array<int, M> other) -> int { N + M }
}
impl Other {
    fn size<T>(self, T x) -> int { self.v }
}
fn send_it<T: send, const N>(Frame<T, N> frame) {
    spawn report(frame);
}
fn report<T: send, const N>(Frame<T, N> frame) {
    print(int_text(array_len(frame.data)));
}
fn main() {
    let x = Frame::<_, _>(array[1; 3]);
    print(int_text(x.size::<1 + 1>(array[2; 2])));
    print(int_text(Other(9).size::<bool>(true)));
    send_it(x);
}
""")
    for driver in STAGES:
        assert run(work, source, driver) == "5\n9\n3\n"

    package = work / "named"
    package.mkdir()
    (package / "lib.rv").write_text("""module samples;
pub struct Batch<const N>(array<int, N> values);
pub fn make<const N>(array<int, N> data) -> Batch<N> { Batch(data) }
pub fn count<const N>(Batch<N> data) -> int { N }
""")
    (package / "main.rv").write_text("""use local samples as s;
const WIDTH = 1 + 2;
fn main() {
    let data: s.Batch<WIDTH> = s.make::<WIDTH>(array[1; WIDTH]);
    print(int_text(s.count(data)));
}
""")
    for driver in STAGES:
        assert run(work, package, driver) == "3\n"
print(f"Generic lengths, methods, modules, aliases, task transfers and {len(BAD)} diagnostics passed")
