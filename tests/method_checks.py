# SPDX-License-Identifier: GPL-3.0-only
"""Check the same operations in a real editor stream, source checks and builds."""
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from module_examples import STAGES, SUFFIX

VALID = """trait Title: send { fn title(self) -> text; }
struct Label(text word);
impl Title for Label { fn title(self) -> text { self.word } }
fn printer<T: Title>(T item) -> fn() -> text { || item.title() }
struct Pair<A,B>(A left, B right);
trait Count { fn size(self) -> int; }
impl<T: integer> Count for Pair<option<T>, T> { fn size(self) -> int { 2 } }
fn count<V: Count>(V value) -> int { value.size() }
struct Boxed<T>(T value);
impl<T> Boxed<T> {
    fn wrap(T value) -> Self { Boxed(value) }
    fn combine<U: integer>(self, U left, U right) -> U { left + right }
    fn scale(self, int n = 5) -> int { n * 2 }
}
fn child<T>(T input) {}
fn submit<T: send>(T input) { spawn child(input); }
fn main() {
    let label = printer(Label("ok"));
    let box = Boxed::<int>.wrap(7);
    let sum = box.combine::<int>(right: 5, left: 4);
    let n = count(Pair(some(3), 8));
    submit(some(2));
    print(f"{label()} {sum} {n} {box.scale()}");
}
"""
# Mark the primary expression, including the exact token within a closure.
CASES = [
    ("struct Cart(int id); fn bad() { Cart(1).@drop_all(); }", "drop_all", "unknown method"),
    ("struct Cart(int id); impl Cart { fn load(self, int qty) {} } "
     "fn bad() { Cart(1).@load(); }", "load", "method load expects"),
    ("struct Item(int id); impl Item { fn create(int n) -> Self { Item(n) } } "
     "fn bad() { let _ = Item.@create(1, 2); }", "create", "associated function Item.create expects"),
    ("fn bad<T>(T item) { let f = || @item; let _ = f(); }", "item", "T: send"),
    ("struct Wrapped<T>(T item); fn bad<T>(T item) { let data = [some(Wrapped(item))]; let f = || @data; }",
     "data", "T: send"),
    ("struct Holder<T>(T item); impl<T> Holder<T> { fn take(self) -> fn() -> T { || @self.item } }",
     "self", "T: send"),
    ("fn child<T>(T value) {} fn bad<T>(T data) { spawn child(@data); }", "data", "T: send"),
    ("fn require<T: send>(T data) {} fn bad<T>(T data) { require(@some(data)); }", "some", "T: send"),
    ("fn same<T>(T x) -> T { x } fn bad<T>(T x) { let f: fn(T) -> T = @same::<T>; let _ = f(x); }",
     "same", "T: send"),
    ("fn bad<T>(T value) { let f = @|n: T| n; let _ = f(value); }", "|", "T: send"),
    ("trait Work { fn run(self); } fn bad<T: Work + send>(T x) { let f = || x.@run(); f(); }",
     "run", "trait Work: send"),
    ("trait Work { fn run(self); } fn bad<T: Work + send>(T x) { let f = |v| v.@run(); f(x); }",
     "run", "trait Work: send"),
    ("trait Tag {} struct Boxed<T>(T item); impl Tag for Boxed<int> {} "
     "fn send_it<T: Tag>(T x) {} fn bad() { send_it(@Boxed(true)); }", "Boxed", "Boxed<bool>: Tag"),
    ("trait Tag {} struct Boxed<T>(T item); impl<T: integer> Tag for Boxed<option<T>> {} "
     'fn ask<V: Tag>(V x) {} fn bad() { ask(@Boxed(some("oops"))); }', "Boxed", "integer"),
    ("trait Tag {} struct Pair<A,B>(A a, B b); impl<T> Tag for Pair<T,T> {} "
     'fn ask<V: Tag>(V x) {} fn bad() { ask(@Pair(1,"two")); }', "Pair", "Pair<int, text>: Tag"),
    ("struct Cell(int n); impl Cell { fn add<U: integer>(self, U n) -> U { n } } "
     "fn bad() { let _ = Cell(1).add(n: @false); }", "false", "integer"),
    ("struct Cell(int n); impl Cell { fn set(self, int n) {} } "
     'fn bad() { Cell(1).set(n: @"oops"); }', '"oops"', "expected `int`"),
]


def invoke(*args, isolated=False, body=None):
    env = dict(os.environ, RUSTV_RAW_ERRORS="0")
    if isolated:
        env.update(PATH="", CARGO=str(root / "missing-cargo"), RUSTC=str(root / "missing-rustc"))
    return subprocess.run([stage, *args], cwd=root, env=env, input=body, capture_output=True, timeout=90)


def stream(source):
    data = json.dumps([[str(main), source]]).encode()
    return f"Content-Length: {len(data)}\r\n\r\n".encode() + data


def feedback(data):
    while data:
        head, data = data.split(b"\r\n\r\n", 1)
        length = int(head.split(b":")[1])
        yield json.loads(data[:length])
        data = data[length:]


with TemporaryDirectory(prefix="RustV typed method ") as folder:
    root = Path(folder)
    main = root / "main.rv"
    program = root / ("app" + SUFFIX)
    baseline = None
    for stage in STAGES:
        main.write_text(VALID)
        for args in (["check", "--fast", main], ["check", main], ["build", main, "-o", program]):
            run = invoke(*args, isolated="--fast" in args)
            assert run.returncode == 0, (args, run.stderr)
        assert subprocess.check_output([program], timeout=20).splitlines() == [b"ok 9 2 10"]
        sources = [VALID]
        reports = [[]]
        for marked, token, message in CASES:
            start = marked.index("@")
            source = marked.replace("@", "") + "\nfn main() {}\n"
            sources.append(source)
            main.write_text(source)
            fast = invoke("check", "--fast", "--json", main, isolated=True)
            assert fast.returncode == 1 and not fast.stderr, fast
            rows = json.loads(fast.stdout)["diagnostics"]
            reports.append(rows)
            expected = ("E0308" if message.startswith("expected") else
                        "E0599" if message.startswith("unknown") else
                        "E0061" if message.endswith("expects") else "E0277")
            row = next((r for r in rows if r["location"]["start"] == start), None)
            assert row and row["code"] == expected and message in row["message"], (stage, marked, rows)
            assert source[start:row["location"]["end"]] == token, (marked, token, row)
            # A missing compiler would fail differently. Require the actual
            # RustV code and source position before any backend is launched.
            for args in (["check", "--fast", main], ["check", main], ["build", main, "-o", program]):
                run = invoke(*args, isolated=True)
                problem = f"main.rv:1:{start + 1}: error[{expected}]"
                assert run.returncode == 1 and problem in run.stderr.decode(), (marked, args, run)
        response = invoke("lsp", "--check-stream", isolated=True, body=b"".join(map(stream, sources)))
        assert response.returncode == 0, response
        actual = [r["diagnostics"] for r in feedback(response.stdout)]
        assert actual == reports, [(a, b) for a, b in zip(actual, reports) if a != b]
        if baseline is None:
            baseline = reports
        assert reports == baseline
        main.write_text("host fn read() -> int; fn read_twice() -> int { read() + read() }")
        plain = invoke("check", "--fast", "--lib", main, isolated=True)
        assert plain.returncode == 0 and b"Compile the host" in plain.stderr, plain
        response = invoke("check", "--fast", "--lib", "--json", main, isolated=True)
        assert response.returncode == 0 and json.loads(response.stdout)["requires"] == ["host"], response
        workspace = root / "workspace"
        library = workspace / "device"
        library.mkdir(parents=True, exist_ok=True)
        (workspace / "RustV.toml").write_text('[workspace]\nmembers = ["device"]\n')
        (library / "RustV.toml").write_text('[package]\nname = "device"\n')
        (library / "lib.rv").write_text(main.read_text())
        response = invoke("check", "--fast", "--workspace", "--json", workspace)
        assert response.returncode == 0 and json.loads(response.stdout)["requires"] == ["host"], response
print("Typed method calls, generic implementations and task captures agree across native builds and editor snapshots")
