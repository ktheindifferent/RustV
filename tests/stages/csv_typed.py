# SPDX-License-Identifier: GPL-3.0-only
"""Compare RustV fixed-column CSV with Python and check atomic file behavior."""
import csv
from pathlib import Path
import random
import subprocess
import tempfile

from library_reference import run_reference
from module_examples import ROOT, STAGES, SUFFIX, run


with tempfile.TemporaryDirectory(prefix="RustV typed records ") as tmp:
    work = Path(tmp)
    app = work / ("record" + SUFFIX)
    (work / "bad.csv").write_bytes(b"name,count\nbroken,oops\nafter,7\n")
    for driver in STAGES:
        assert run(work, ROOT / "tests/programs/formats/csv_typed.rv", driver) == (
            'CSV record 3 field "count": expected an integer\ntyped CSV ok\n')
        subprocess.run([driver, "build", ROOT / "tests/programs/formats/csv_records.rv", "-o", app],
                       check=True, timeout=180)
        assert subprocess.check_output([app], cwd=work, timeout=30) == (
            b'CSV record 2 field "count": expected an integer\n')
        assert (work / "typed.csv").read_bytes() == b'name,count\n"green\ntea",3\nmilk,4\n'
        assert (work / "plain.csv").read_bytes() == b"pear,12\n"
        for body, message in (
            ("fn a<T>(text data) -> result<list<T>> { csv.decode(data) }", "declare `T: csv`"),
            ("fn a<T: csv>(csv.Input f) -> result<option<T>> { csv.read_record(f) }",
             "declare `T: csv + send`"),
            ("fn a<T: csv + csv>() {}", "duplicate bound csv for T"),
            ("fn main() { csv.columns::<int>(); }", "expected a CSV-compatible record"),
            ("fn main() { csv.encode([true]); }", "expected a CSV-compatible record"),
            ('use std json; json struct Record(int x); fn main() { csv.decode::<Record>("x"); }',
             "expected a CSV-compatible record"),
            ("csv struct Empty();", "at least one column"),
            ("csv struct Bad(list<int> items);", "CSV field items"),
            ("fn main() { let items = csv.columns::<A, B>(); }", "typed CSV expects 1"),
        ):
            source = work / "bad.rv"
            source.write_text(f"use std csv;\n{body}\n", encoding="utf-8")
            result = subprocess.run([driver, "emit-module", source, "-o", work / "bad.rs"],
                                    capture_output=True, text=True, timeout=30)
            assert result.returncode and message in result.stderr, (driver, result)

    run_reference(STAGES[-1], work, "csv", {
        "Decode named columns": "item count region\ntea 3\nmilk 7\nsaved\n",
        "Use a different delimiter": "30\n",
        "Stream typed records": "10 sold\n",
    })

    # Reordered headers, extra columns, embedded quotes, CRLF and Unicode.
    rng = random.Random(1035)
    rows = []
    with (work / "source.csv").open("w", encoding="utf-8", newline="") as out:
        data = csv.writer(out)
        data.writerow(["amount", "unused", "note", "name"])
        for index in range(512):
            text = "".join(rng.choices('A, BC\r\n"茶🌱\t', k=rng.randrange(20)))
            note = str(index) if rng.getrandbits(1) else ""
            amount = str(rng.randrange(2**64))
            data.writerow([amount, "extra", note, text])
            rows.append([text, amount, note])

    project = work / "project"
    project.mkdir()
    module = project / "stock.rv"
    module.write_text("module stock;\nuse std csv;\npub csv struct Row(text name, int amount, option<text> note);\n",
                      encoding="utf-8")
    main = project / "main.rv"
    main.write_text("""use std csv;
use local stock;
fn main() -> result<unit> {
    let spec = csv.dialect();
    let input = csv.reader(some(path("source.csv")), spec)?;
    let output = csv.writer(some(path("result.csv")), spec)?;
    while let some(item) = csv.read_record::<stock.Row>(input)? {
        csv.write_record(output, item)?;
    }
    csv.finish(output)
}
""", encoding="utf-8")
    subprocess.run([STAGES[-1], "build", project, "-o", app], check=True, timeout=180)
    subprocess.run([app], cwd=work, check=True, timeout=30)
    with (work / "result.csv").open(encoding="utf-8", newline="") as out:
        assert list(csv.reader(out)) == [["name", "amount", "note"], *rows]

    # Choose consecutive values at every finite exponent, including
    # subnormals and the overflow boundary. An exact rational midpoint
    # and one decimal unit either side avoid double rounding via Python.
    cases = 0
    for width, bias, path in ((23, 127, "single.csv"), (52, 1023, "double.csv")):
        with (work / path).open("w", encoding="ascii", newline="") as out:
            out.write("value,want\n")
            mask = (1 << width) - 1
            for exponent in range(2 * bias + 1):
                fraction = mask if exponent == 2 * bias else (0, 1, mask - 1, mask)[exponent % 4]
                lower = (exponent << width) | fraction
                significand = fraction + ((1 << width) if exponent else 0)
                power = max(1, exponent) - bias - width - 1
                midpoint = (2 * significand + 1) * (1 << max(0, power)) * 5 ** max(0, -power)
                sign = "-" if exponent % 3 == 0 else ""
                sign_bit = (2 * bias + 2) << width if sign else 0
                for offset in (-1, 0, 1):
                    upper = offset > 0 or (offset == 0 and lower % 2 == 1)
                    want = sign_bit | (lower + int(upper))
                    out.write(f"{sign}{10 * midpoint + offset}e{min(0, power) - 1},{want}\n")
                    cases += 1
    rounding = work / "rounding.rv"
    rounding.write_text("""use std csv;
use std fs;
use std math;
csv struct Check<T>(T value, int want);
fn main() -> result<unit> {
    let a = csv.decode::<Check<f32>>(fs.read_text_bounded(path("single.csv"), 8000000)?)?;
    let b = csv.decode::<Check<f64>>(fs.read_text_bounded(path("double.csv"), 8000000)?)?;
    for row in csv.decode::<Check<f32>>(csv.encode(a)?)? {
        if math.bits(row.value) != row.want { return err("f32 " + int_text(row.want)); }
    }
    for row in csv.decode::<Check<f64>>(csv.encode(b)?)? {
        if math.bits64(row.value) != row.want { return err("f64 " + int_text(row.want)); }
    }
    print(int_text(list_len(a) + list_len(b)));
    ok(())
}
""", encoding="utf-8")
    subprocess.run([STAGES[-1], "build", rounding, "-o", app], check=True, timeout=180)
    assert subprocess.check_output([app], cwd=work, text=True, timeout=60) == f"{cases}\n"
print(f"CSV schemas, diagnostics, streams, failed writes, 512 Python rows and {cases} rounding cases passed")
