// SPDX-License-Identifier: GPL-3.0-only
"use strict";
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const root = path.resolve(__dirname, "../..");
const {createRunner} = require(process.env.RUSTV_WORKER || path.join(root, "build/worker.cjs"));
const binary = new WebAssembly.Module(fs.readFileSync(path.join(root, "build/rustv-frontend.wasm")));
const run = createRunner();
const tests = (source, options) => run({type: "tests", binary, source, args: ["unused"], stdin: "ignored", ...options});
const read = name => fs.readFileSync(path.join(root, "docs/tutorials", name));
const sign = read("test-a-sign.rv").toString();
const name = "tests/fixtures/greeting.txt";
const assets = [[name, read(name)]];
const before = tests(sign, {assets});
assert.equal(before.status, 1, before.error);
assert.deepEqual(before.tests.map(t => [t.name, t.file, t.line, t.column, t.pass]), [
    ["test_greeting", "main.rv", 11, 5, false], ["test_source_size", "main.rv", 15, 1, true]
]);
assert.match(before.stdout, /expected "HELLO!", received "HELLO"[\s\S]*1 passed, 1 failed/);
assert.equal(before.trace, undefined);
const fixed = tests(sign.replace("text.upper(word)", 'text.upper(word) + "!"'), {assets});
assert.equal(fixed.status, 0, fixed.error);
assert.match(fixed.stdout, /2 passed, 0 failed/);

// Exercise exactly the same source as the three native stages. Several
// helpers have a parameter named check alongside the public test.check.
const shared = tests(fs.readFileSync(path.join(root, "tests/programs/runtime/test_suite.rv"), "utf8"));
assert.equal(shared.status, 0, shared.error || shared.stdout);
assert.equal(shared.tests.length, 5);
const failures = path.join(root, "tests/programs/runtime/assertion_failures");
const rejected = tests(fs.readFileSync(failures + ".rv", "utf8"));
assert.equal(rejected.status, 1, rejected.error || rejected.stdout);
assert.deepEqual(rejected.tests.map(t => `${t.line}:${t.column}: ${t.error}`),
                 fs.readFileSync(failures + ".txt", "utf8").trimEnd().split(/\r?\n/));
const extended = tests(`use std test as verify;
fn test_wrong() { verify.fails(ok(7), "quantity"); }
fn test_missing() { verify.present(none::<int>()); }
fn test_table() -> result<unit> {
    verify.table([("row", 42)], |x| err(f"bad {x}"))
}
fn test_snapshot() -> result<unit> {
    verify.snapshot("greeting.txt", "hello")?;
    verify.snapshot_bytes("greeting.txt", b"hello")?;
    verify.fails(verify.snapshot("greeting.txt", "hello!"), "mismatch at byte 5");
    verify.fails(verify.snapshot_bytes("../bad", b""), "relative path");
    ok(())
}`, {assets});
assert.equal(extended.status, 1, extended.error || extended.stdout);
assert.deepEqual(extended.tests.map(t => [t.name, t.error]), [
    ["test_missing", "expected some, received none"], ["test_snapshot", ""],
    ["test_table", "Error: case 0 (row): bad 42"],
    ["test_wrong", "expected error containing quantity, received success"]
]);
assert.deepEqual(extended.tests.map(t => t.line), [3, 7, 4, 2]);
assert.match(tests('use std test; fn test_native() { test.command(path("tool"), ["arg"]); }').stdout,
             /unavailable in the playground/);

const mixed = `use std test;
use std io;
fn main() { test.expect(false, "do not run main"); }
fn bench_example() -> bool { false }
fn test_z_later() { print("still running"); }
fn test_returned_false() -> bool { false }
fn test_code() -> int { 3 }
fn test_large() -> int { 256 }
fn test_ok() -> result<int> { ok(0) }
fn test_error() -> result<unit> { err("expected error") }
fn test_assertion() { print("only this test"); test.equal(2, 3); }
fn test_input() -> result<unit> {
    test.equal(list_len(args()), 0);
    test.expect(is_none(io.read_line()?), "empty input");
    return ok(());
}
fn test_limit() { while true {} }
fn test_output() { for i in 0..400 { print("long"); } }
`;
const results = tests(mixed);
assert.equal(results.status, 1, results.error);
assert.deepEqual(results.tests.map(t => [t.name, t.error]), [
    ["test_assertion", "expected 3, received 2"], ["test_code", "exit status 3"],
    ["test_error", "Error: expected error"], ["test_input", ""], ["test_large", "exit status 1"],
    ["test_limit", "execution limit reached. Check the loop or try a smaller input."],
    ["test_ok", ""], ["test_output", ""], ["test_returned_false", "returned false"], ["test_z_later", ""]
]);
assert.equal(results.tests[0].output, "only this test\n");
assert.equal(results.tests.find(t => t.name === "test_output").output.length, 1024);
assert.equal(results.tests.at(-1).output, "still running\n");
assert.match(results.stdout, /4 passed, 6 failed/);
assert.doesNotMatch(results.stdout, /do not run main/);

const helper = `module test_station;
use std test;
fn ordinary() { test.expect(false, "🚉"); test.equal(3, 3); }
fn test_greeting() { ordinary(); }
`;
const library = `// fn test_comment() {}
fn helper() -> text { "fn test_text() {}" }
fn test_greeting() -> bool { true }
`;
const options = {assets: [["tests/extra.rv", Buffer.from(helper)]]};
const all = tests(library, options);
assert.equal(all.status, 1, all.error);
assert.deepEqual(all.tests.map(t => t.name), ["test_greeting", "test_station.test_greeting"]);
const packageOnly = tests(library, {...options, testNames: ["test_greeting"]});
assert.deepEqual(packageOnly.tests, [all.tests[0]]);
assert.match(tests(library, {testNames: ["test_removed"]}).error, /changed during the run/);
const selected = tests(library, {...options, trace: true, testName: "test_station.test_greeting"});
assert.deepEqual(selected.tests, [all.tests[1]]);
assert.equal(selected.tests[0].file, "tests/extra.rv");
assert.equal(selected.tests[0].line, 3);
assert.ok(selected.trace.steps.length > 0);
assert.equal(selected.trace.steps[0].stack[0], "test_station.test_greeting");
assert.equal(selected.trace.steps.at(-1).file, "tests/extra.rv");
const traceFrom = {file: "tests/extra.rv", line: 3, visit: 1};
const focused = tests(library, {...options, trace: true, testName: "test_station.test_greeting", traceFrom});
assert.deepEqual(focused.tests, selected.tests);
assert.deepEqual(focused.trace.from, {...traceFrom, hits: 1});
assert.deepEqual(focused.trace.steps[0].stack, ["test_station.test_greeting", "test_station.ordinary"]);
assert.doesNotThrow(() => JSON.stringify(selected));
assert.match(tests(library, {testName: "test_missing"}).error, /No matching test/);
assert.match(tests('fn main() { print("fn test_ghost() {}"); }').error, /No matching test/);
assert.match(tests("fn test_wrong(int n) {}").error, /without parameters/);
assert.match(tests("fn test_generic<T>() {}").error, /without parameters/);
assert.match(tests('fn test_text() -> text { "no" }').error, /a test must return/);
assert.match(tests("fn test_code() -> result<unit, int> { err(4) }").error, /test errors must be text/);
assert.match(tests(Array.from({length: 65}, (_, i) => "fn test_" + i + "() {}").join("\n")).error, /rustv test/);
assert.equal(run({source: sign, assets, args: [], stdin: "", binary}).stdout, "HELLO\n");
console.log("Browser project tests, isolation, limits, diagnostics, library modules and single-case traces passed");
