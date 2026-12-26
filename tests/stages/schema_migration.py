# SPDX-License-Identifier: GPL-3.0-only
"""Read old and new JSON and CSV, including streaming from a named module."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from module_examples import ROOT, STAGES, SUFFIX, run

OUTPUT = '{"humidity_pct":0,"site":"field"}\nmigration ok\n'
ERRORS = (
    ('struct A(alias("old") int value);', "require a json or csv record"),
    ('csv struct A(alias("value") int value);', "duplicate input name"),
    ('csv struct A(alias("next") int value, int next);', "duplicate input name"),
    ('json struct A(alias("n") int value, alias("n") int next);', "duplicate input name"),
    ('csv struct A(alias("") int value);', "nonempty string literal"),
    ('csv struct A(alias("n") alias("n") int value);', "duplicate input name"),
    ('csv struct A(default(1) int x, default(2) int x);', "duplicate default for field"),
    ('csv struct A(alias("位置") int value, alias("位置") int other);', "duplicate input name"),
    ('json struct A(default((1 + 2)) value);', "expected a field type"),
    ('csv strict struct A(private int value);', "automatic decoding would bypass private fields"),
    ('json struct A(alias(3) int value);', "nonempty string literal"),
    ('json struct A(default() int value);', "needs a constant"),
    ('json struct A(default(3) default(4) int value);', "duplicate default"),
    ('json struct A(default(f()) int value);', "needs a constant default"),
    ('json struct A(default(2) bool value);', "expected `bool`"),
    ('csv struct A(default(false) option<text> value);', "expected `text`"),
    ('json strict strict struct A(int value);', "duplicate strict"),
    ('strict struct A(int value);', "strict requires"),
)
LIB = '''module humidity;
use std csv;
use std json;
const FALLBACK = 6;
pub json struct Flags(default(1 < 2) bool ok, default(1 << 3) int mask);
pub csv strict struct Item(alias("旧") alias("rh") int humidity_pct, default((FALLBACK + 3)) int calibrated);
'''
APP = '''use std csv;
use local humidity;
fn main() -> result<unit> {
    let input = csv.reader(some(path("old.csv")), csv.dialect())?;
    let output = csv.writer(some(path("new.csv")), csv.dialect())?;
    while let some(row) = csv.read_record::<humidity.Item>(input)? {
        csv.write_record(output, row)?;
    }
    csv.finish(output)
}
'''

WRITERS = r"""use std json;
use std csv;
json struct Empty();
type Tag = option<text>;
json sparse struct Data<S: json, T>(alias("old") Tag first, S data, option<T> last);
csv struct Row<T>(T value);
fn main() -> result<unit> {
    let data: Data<Empty,int> = json.decode("{\"old\":null,\"data\":{}}")?;
    let row: Row<text> = json.decode("{\"value\":\"ok\"}")?;
    print(json.encode_record(data)?);
    print(json.encode_record(Data(some("x"),row,some(7)))?);
    ok(())
}
"""
WRITTEN = '{"data":{}}\n{"first":"x","data":{"value":"ok"},"last":7}\n'


with TemporaryDirectory(prefix="RustV old records ") as tmp:
    work = Path(tmp)
    project = work / "app"
    project.mkdir()
    (project / "records.rv").write_text(LIB, encoding="utf-8")
    (project / "main.rv").write_text(APP, encoding="utf-8")
    (work / "old.csv").write_bytes(b"rh\n0\n72\n")
    records = work / "records.rv"
    records.write_text(WRITERS, encoding="utf-8")
    writers = []
    for driver in STAGES:
        assert run(work, records, driver) == WRITTEN
        host = work / "records.rs"
        subprocess.run([driver, "emit-module", records, "-o", host], check=True, timeout=60)
        generated = host.read_text(encoding="utf-8")
        assert generated.count(" serde::Serialize for rv_") == 3
        assert generated.count("serde::Deserialize<'de> for rv_") == 3
        assert "#[serde(" not in generated
        assert "#[derive(rustv_modules::serde" not in generated
        writers.append(generated)
        source = work / "invalid.rv"
        for declaration, message in ERRORS:
            source.write_text(f"use std csv;\nuse std json;\n{declaration}\nfn main() {{}}\n", encoding="utf-8")
            reply = subprocess.run([driver, "check", "--fast", source], capture_output=True,
                                   text=True, timeout=30)
            assert reply.returncode and message in reply.stderr, (driver, declaration, reply)
        assert run(work, ROOT / "tests/programs/storage/schema_migration.rv", driver) == OUTPUT
        app = work / ("convert" + SUFFIX)
        subprocess.run([driver, "build", project, "-o", app], check=True, timeout=180)
        subprocess.run([app], check=True, cwd=work, timeout=30)
        assert (work / "new.csv").read_bytes() == b"humidity_pct,calibrated\n0,9\n72,9\n"
        (work / "new.csv").unlink()

    assert len(set(writers)) == 1

print("JSON and CSV migrations, schema diagnostics and streaming upgrade passed")
