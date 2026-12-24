// SPDX-License-Identifier: GPL-3.0-only
// Compare a project with two local dependencies on native and web.
"use strict";
const assert = require("node:assert/strict");
const cp = require("node:child_process");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const {pathToFileURL} = require("node:url");
const {compiledProgram} = require("../../web/worker.js");

const compiler = path.resolve(process.argv[2]);
const root = path.resolve(__dirname, "../../examples/stations");
const project = path.join(root, "report");
const work = fs.mkdtempSync(path.join(os.tmpdir(), "station browser "));
const pageFile = path.join(work, "report.html");
const app = path.join(work, process.platform === "win32" ? "report.exe" : "report");
const binary = path.join(work, "report.wasm");

async function browserTest(engine, cases) {
    const browser = await engine.launch({headless: true});
    try {
        const page = await browser.newPage({offline: true});
        const errors = [];
        page.on("pageerror", error => errors.push(error.message));
        page.on("request", req => {
            if (!/^(file:|blob:|data:)/.test(req.url())) errors.push(req.url());
        });
        await page.goto(pathToFileURL(pageFile).href);
        for (const {stdin, status, stdout, stderr} of cases) {
            if (stdin) {
                await page.fill("#stdin", stdin);
                await page.click("#run-program");
            }
            await page.waitForFunction(([code, out, err]) =>
                document.querySelector("#status").textContent === "Exit code " + code &&
                document.querySelector("#stdout").textContent === out &&
                document.querySelector("#stderr").textContent === err, [status, stdout, stderr]);
        }
        assert.deepEqual(errors, []);
    } finally {
        await browser.close();
    }
}

async function main() {
    const run = (...args) => cp.execFileSync(compiler, args, {cwd: work, timeout: 240000});
    run("build", project, "-o", app);
    run("web", "--console", project, "-o", binary);
    run("web", "--console", project, "-o", pageFile);
    const web = compiledProgram(fs.readFileSync(binary));
    const cases = ["", "old", "malformed", "current"].map(name => {
        const stdin = name ? fs.readFileSync(path.join(root, "data", name + ".csv"), "utf8") : "";
        const native = cp.spawnSync(app, [], {input: stdin, cwd: work, encoding: "utf8", timeout: 30000});
        assert.equal(native.status, name === "malformed" ? 1 : 0, native.stderr);
        const result = web({args: [], stdin});
        for (const key of ["status", "stdout", "stderr"]) assert.equal(result[key], native[key], name + " " + key);
        return {stdin, status: native.status, stdout: native.stdout, stderr: native.stderr};
    });
    if (process.argv.includes("--browser")) {
        const {chromium, firefox} = require("playwright");
        for (const engine of [chromium, firefox]) await browserTest(engine, cases);
    }
    console.log("Station reports, malformed rows and empty input matched on native and compiled WebAssembly");
}
main().catch(error => { console.error(error); process.exitCode = 1; })
    .finally(() => fs.rmSync(work, {recursive: true, force: true}));
