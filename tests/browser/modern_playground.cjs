// SPDX-License-Identifier: GPL-3.0-only
// tests/sdk/language_programs.py supplies the same cases to all three targets.
"use strict";
const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const {createRunner} = require("../../build/worker.cjs");
const binary = new WebAssembly.Module(fs.readFileSync(path.join(__dirname, "../../build/rustv-frontend.wasm")));
const run = source => createRunner()({binary, source, args: [], stdin: ""});

const cases = JSON.parse(fs.readFileSync(0, "utf8"));
for (const [file, expected] of Object.entries(cases)) {
    const r = run(fs.readFileSync(file, "utf8"));
    assert.equal(r.status, 0, file + " " + (r.error || r.stderr));
    assert.equal(r.stdout, expected, file);
    assert.equal(r.stderr, "", file);
}
for (const [source, error] of [
    ["fn main() { let huge = array[1; 16385]; }", /collection is too large/],
    ["fn main() { let n = 2; let values = array[0; 2]; print(int_text(values[n])); }", /index out of bounds/],
    ["fn main() { let mut byte = 255u8; byte += 1u8; }", /u8 overflow/],
    ["fn take<T, const N>(array<T, N> a, array<T, N> b) {} fn main() { take(array[0], array[1, 2]); }",
        /expected array length 1/],
    ["struct P(int n); impl P { fn again(self) -> int { self.again() } } fn main() { P(1).again(); }",
        /call depth exceeds 96/],
    ["fn main() { for i in 0..10000 { let values = array[i; 128]; } }", /execution limit reached/],
    ["fn main() { let mut values = array[0; 16384]; for i in 0..128 { let keep = values; values[0] = i; } }",
        /allocation limit reached/],
]) {
    assert.match(run(source).error || "", error, source);
}
const shadowed = run("fn main() { let array = [9]; print(int_text(array[0])); }");
assert.equal(shadowed.stdout, "9\n", shadowed.error);
const solution = Object.keys(cases).find(file => file.endsWith("sensor_peaks.rv"));
const adjusted = run(fs.readFileSync(solution, "utf8").replace("-16i16);", "-14i16);").replace(", 45u8);", ", 44u8);"));
assert.equal(adjusted.stdout, "freezer -14 within limit\nhumidity 45 above limit\n", adjusted.error);
const exported = run('fn id<T>(T v) -> T { v } fn main() { let as_int = id::<int>; print(int_text(as_int(7))); }');
assert.equal(exported.stdout, "7\n", exported.error);
console.log(Object.keys(cases).length + " playground programs matched, including generic methods and stored functions. Resource checks passed.");
