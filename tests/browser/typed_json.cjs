// SPDX-License-Identifier: GPL-3.0-only
"use strict";
const assert = require("node:assert/strict");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const cp = require("node:child_process");
const {createRunner} = require("../../build/worker.cjs");
const {compiledGame} = require("../../web/worker.js");
const root = path.resolve(__dirname, "../..");
const binary = new WebAssembly.Module(fs.readFileSync(path.join(root, "build/rustv-frontend.wasm")));
const run = source => createRunner()({source, binary, args: [], stdin: ""});
const expected = '{"levels":[{"name":"Orchard","coins":18446744073709551615}],"names":{"2":"A","12":"B"},"badges":[3,8],"icon":[0,255],"delta":-9223372036854775808}\nGrove 7\n';
const program = fs.readFileSync(path.join(__dirname, "../programs/types/typed_json.rv"), "utf8");
const result = run(program);
assert.equal(result.status, 0, result.error || result.stderr);
assert.equal(result.stdout, expected);
const sparse = run(fs.readFileSync(path.join(__dirname, "../programs/types/sparse_records.rv"), "utf8"));
assert.equal(sparse.status, 0, sparse.error || sparse.stderr);
const migration = 'use std json; const BASE = 7; json sparse strict struct Data(' +
    'alias("humidity") default(BASE + 1) int humidity_pct, default("field") option<text> site);' +
    'fn main() -> result<unit> { ';
const migrate = raw => run(migration +
    'let n: Data = json.decode(' + JSON.stringify(raw) + ')?; print(json.encode_record(n)?); ok(()) }');
assert.equal(migrate('{"humidity":0}').stdout, '{"humidity_pct":0,"site":"field"}\n');
assert.equal(migrate('{"site":null}').stdout, '{"humidity_pct":8}\n');
assert.match(migrate('{"humidity":0,"humidity_pct":1}').stderr, /\$\.humidity_pct: duplicate field/);
assert.match(migrate('{"extra":0}').stderr, /\$\.extra: unknown field/);
assert.match(migrate('{"humidity":null}').stderr, /\$\.humidity: expected int/);
const prefix = 'use std json; json struct Data(list<int> scores); fn main() -> result<unit> { ';
const mismatch = run(prefix + 'let n: Data = json.decode("{\\"scores\\":[1,true]}")?; return ok(()); }');
assert.match(mismatch.stderr, /\$\.scores\[1\].*expected int/);
const unclear = run(prefix + 'let n = json.decode("[]")?; return ok(()); }');
assert.match(unclear.error, /give json.decode a type/);
const saves = fs.readFileSync(path.join(__dirname, "../programs/storage/versioned_storage.rv"), "utf8");
const saved = run(saves);
assert.equal(saved.status, 0, saved.error || saved.stderr);
assert.equal(saved.stdout, '{"level":2,"stars":3}\n');
console.log("Playground typed JSON and versioned saves passed");
if (process.argv[2]) {
    const compiler = path.resolve(process.argv[2], "rustv1");
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), "typed json "));
    try {
        const application = 'use lantern;\n' + program.replace('let land =',
            'let page = lantern.frame(64, 32)?;\n    lantern.clear(page, 0x163451);\n    let land =');
        fs.writeFileSync(path.join(dir, "main.rv"), application);
        assert.equal(run(application).stdout, expected);
        const exec = (...args) => cp.execFileSync(compiler, args, {cwd: dir, encoding: "utf8", timeout: 90000});
        assert.equal(exec("run", "main.rv"), expected);
        exec("web", "main.rv", "-o", "level.wasm");
        const wasm = compiledGame(fs.readFileSync(path.join(dir, "level.wasm")))({args: []});
        assert.equal(wasm.stdout, expected, wasm.error || wasm.stderr);
        assert.equal(wasm.frame.width, 64);
        const progress = 'use lantern;\n' + saves.replace('let app =',
            'let page = lantern.frame(32, 32)?; lantern.clear(page, 0x123456); let app =');
        fs.writeFileSync(path.join(dir, "main.rv"), progress);
        exec("web", "main.rv", "-o", "progress.wasm");
        const restored = compiledGame(fs.readFileSync(path.join(dir, "progress.wasm")))({args: []});
        assert.equal(restored.stdout, saved.stdout, restored.error || restored.stderr);
        const tools = fs.readFileSync(path.join(__dirname, "../programs/collections/sequence_tools.rv"), "utf8");
        const check = tools.replace("use std test;", "use lantern;")
            .replace("fn main()", "fn verify<T: eq>(T a, T b) { if a != b { print(\"mismatch\"); } }\nfn main()")
            .replaceAll("test.equal(", "verify(")
            .replace("let part =", "let page = lantern.frame(32, 32)?; lantern.clear(page, 0); let part =");
        fs.writeFileSync(path.join(dir, "main.rv"), check);
        exec("web", "main.rv", "-o", "text.wasm");
        const lines = compiledGame(fs.readFileSync(path.join(dir, "text.wasm")))({args: []});
        assert.equal(lines.stdout, "Sequences passed\n", lines.error || lines.stderr);
        // The two compilers share a schema. Match successful encodings,
        // failure paths and byte positions for both kinds of input.
        const binding = String.raw`
use std json;
use lantern;
json sparse strict struct Row<T>(alias("old") T field, default(7) int number, option<text> note);
json struct Link(int id, option<box<Link>> tail);
fn show<T: json>(result<T> decoded) {
    let output = match decoded {
        ok(value) { json.encode_record(value) }
        err(message) { err(message) }
    };
    match output {
        ok(value) { print(value); }
        err(message) { print(message); }
    }
}
fn check<T: json>(text raw) -> result<unit> {
    show::<T>(json.decode(raw));
    show::<T>(json.from_value(json.parse(raw)?));
    ok(())
}
fn main() -> result<unit> {
    let page = lantern.frame(8,8)?;
    lantern.clear(page,0);
    check::<Row<list<i8>>>("{\"old\":[-128,127]}")?;
    check::<Row<list<i8>>>("{\"old\":[0,128]}")?;
    check::<Row<int>>("{\"field\":2,\"old\":3}")?;
    check::<Row<int>>("{\"extra\":2}")?;
    check::<Row<option<int>>>("{}")?;
    check::<Row<int>>("[1]")?;
    check::<Link>("{\"id\":1,\"tail\":{\"id\":2}}")?;
    check::<map<int,text>>("[[9,\"a\"],[2,\"b\"]]")?;
    check::<map<int,text>>("[[1,\"a\"],[1,\"b\"]]")?;
    check::<map<int,text>>("{\"\\u0031\":\"b\"}")?;
    check::<map<bool,bytes>>("{\"true\":[0,255]}")?;
    check::<map<text,json.Value>>("{\"α\":[true,null,{}]}")?;
    check::<result<int>>("{\"Ok\":17}")?;
    check::<result<int>>("{\"Err\":7}")?;
    check::<(text,int,bool)>("[\"x\",1,true]")?;
    check::<(text,int,bool)>("[\"x\"]")?;
    check::<set<int>>("[3,2,2]")?;
    check::<array<i16,3>>("[1,2]")?;
    check::<u32>("4294967296")?;
    check::<i64>("-9223372036854775808")?;
    check::<f32>("1.000000059604644775390626")?;
    ok(())
}`;
        fs.writeFileSync(path.join(dir, "main.rv"), binding);
        const reference = exec("run", "main.rv");
        assert.match(reference, /"field":\[-128,127\]/);
        assert.match(reference, /expected i8/);
        exec("web", "main.rv", "-o", "binding.wasm");
        const bound = compiledGame(fs.readFileSync(path.join(dir, "binding.wasm")))({args: []});
        assert.equal(bound.stdout, reference, bound.error || bound.stderr);

        console.log("Native and compiled WebAssembly typed JSON matched the playground");
    } finally { fs.rmSync(dir, {recursive: true, force: true}); }
}
