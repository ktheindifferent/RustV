# SPDX-License-Identifier: GPL-3.0-only
"""Private fields protect construction, projection, matching and automatic decoding."""
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from module_examples import STAGES, SUFFIX

LIBRARY = """module climate;
pub struct Humidity(private int raw, text unit);
pub struct Reading(int raw);
pub struct Boxed<T>(private T value);
pub fn valid(int value) -> result<Humidity> {
    if value > 100 { return err("outside humidity range"); }
    ok(Humidity(value, "pct"))
}
pub fn box_it<T>(T value) -> Boxed<T> { Boxed(value) }
"""
SIBLING = """module climate;
impl Humidity {
    pub fn percent(self) -> int { self.raw }
    pub fn capped(self) -> Humidity { Humidity::{ raw: 100, ..self } }
}
"""
CLIENT = """use local climate as c;
type Wet = c.Humidity;
fn pass<T>(T value) -> T { value }
fn main() -> result<unit> {
    let low = c.valid(0)?;
    let high = c.valid(100)?;
    let h: Wet = pass(c.valid(42)?);
    let c.Humidity::{ unit, .. } = h;
    if low.percent() != 0 || high.percent() != 100 || is_ok(c.valid(150)) { return err("range"); }
    if h.capped().percent() != 100 { return err("method"); }
    let mut open = c.Reading(1);
    open.raw = 2;
    let changed = c.Reading::{raw: 3, ..open};
    print(f"{h.percent()} {unit} {changed.raw}");
    ok(())
}
"""
CASES = [
    ('c.Humidity(150, "pct");', "private fields"),
    ('c.Humidity::{raw: 150, unit: "pct"};', "private fields"),
    ('c.Humidity::{raw: 150, ..h};', "private fields"),
    ('c.Humidity::{unit: "other", ..h};', "private fields"),
    ("let n = h.raw;", "is private"),
    ("let n = pass(h).raw;", "is private"),
    ("let n = c.valid(42)?.raw;", "is private"),
    ("let mut b = h; b.raw = 150;", "is private"),
    ("let mut b = [h]; b[0].raw += 150;", "is private"),
    ("let c.Humidity::{ raw, .. } = h;", "is private"),
    ("if let c.Humidity::{ raw: n, .. } = h { print(int_text(n)); }", "is private"),
    ("for c.Humidity::{ raw, .. } in [h] { print(int_text(raw)); }", "is private"),
    ("let n = match h { c.Humidity::{ raw: value, .. } { value } };", "is private"),
    ("let b = c.Boxed::<int>(150);", "private fields"),
    ("let n = c.box_it(h).value;", "is private"),
    ('let bad: c.Humidity = json.decode("{}")?;', "JSON-compatible"),
    ('let bad = json.decode::<Wet>("{}")?;', "JSON-compatible"),
    ('let bad: list<c.Humidity> = csv.decode("raw")?;', "compatible"),
    ('let make: fn(int, text) -> Wet = c.Humidity;', "private fields"),
]


def invoke(*command, bare=False):
    return subprocess.run(command, capture_output=True, text=True, timeout=90,
                          env=dict(os.environ, PATH="") if bare else None)


with TemporaryDirectory(prefix="RustV restricted records ") as folder:
    root = Path(folder)
    package = root / "gauge"
    package.mkdir()
    (package / "RustV.toml").write_text('[package]\nname = "gauge"\n')
    (package / "climate.rv").write_text(LIBRARY)
    (package / "methods.rv").write_text(SIBLING)
    client = package / "main.rv"
    client.write_text(CLIENT)
    output = root / ("program" + SUFFIX)
    for driver in STAGES:
        build = invoke(driver, "build", package, "-o", output)
        assert build.returncode == 0, build
        assert subprocess.check_output([output], text=True, timeout=15) == "42 pct 3\n"
        public = json.loads(subprocess.check_output([driver, "doc", "--json", package], text=True))
        items = {item["qualified"]: item for item in public["items"]}
        assert "climate.Humidity.raw" not in items and "climate.Humidity.unit" in items
        assert "climate.Reading.raw" in items and "climate.Boxed.value" not in items
        humidity = items["climate.Humidity"]
        assert "private constructor" in humidity["signature"] and humidity["params"] == [], humidity

    # A Rust host can also publish the generated module in a library.
    # Check the real visibility from another crate, including constructors.
    records = root / "records.rv"
    records.write_text("struct Closed(private int secret, int shown);\nstruct Open(int value);\n")
    generated = root / "records.rs"
    snapshots = []
    for driver in STAGES:
        generated_run = invoke(driver, "emit-module", records, "-o", generated)
        assert generated_run.returncode == 0, generated_run
        snapshots.append(generated.read_bytes())
    assert len(set(snapshots)) == 1
    lib = root / "librecords.rlib"
    options = ["rustc", "--edition=2021", "--crate-type=lib", "-Awarnings"]
    compiled = invoke(*options, generated, "-o", lib)
    assert compiled.returncode == 0, compiled
    consumer = root / "consumer.rs"
    for body, diagnostic in [
        ("let _ = r.p_shown; let _ = records::rv_Open(1);", None),
        ("let _ = r.p_secret;", "E0616"),
        ("let _ = records::rv_Closed(150, 1);", "E0603"),
        ("let _ = records::rv_Closed { p_secret: 150, p_shown: 1 };", "E0451"),
    ]:
        consumer.write_text("fn check(r: records::rv_Closed) {" + body + "}")
        result = invoke(*options, consumer, "--extern", f"records={lib}", "-o", root / "client.rlib")
        assert (result.returncode == 0) == (diagnostic is None), result
        if diagnostic:
            assert diagnostic in result.stderr, result

    for code, reason in CASES:
        imports = "use std json;\n" if "json." in code else "use std csv;\n" if "csv." in code else ""
        client.write_text(imports + CLIENT.replace("    ok(())", "    " + code + "\n    ok(())"))
        answers = []
        for driver in STAGES:
            check = invoke(driver, "check", "--fast", "--json", package, bare=True)
            assert check.returncode == 1, (code, check)
            issues = json.loads(check.stdout)["diagnostics"]
            assert any(reason in issue["message"] for issue in issues), (code, issues)
            assert all(Path(x["location"]["path"]) == client for x in issues), (code, issues)
            answers.append(issues)
            full = invoke(driver, "build", package, "-o", output)
            assert full.returncode == 1 and reason in full.stderr, (code, full)
        assert all(answer == answers[0] for answer in answers)
    client.write_text(CLIENT)
    for format in ("csv", "json", "json sparse"):
        source = root / "bad.rv"
        source.write_text(f"use std {format.split()[0]}; {format} struct Raw(private int value);")
        for driver in STAGES:
            bad = invoke(driver, "check", "--fast", "--lib", source, bare=True)
            assert bad.returncode == 1 and "automatic decoding" in bad.stderr, bad
print(f"Private constructors, field access, patterns, reference visibility and {len(CASES)} client errors passed")
