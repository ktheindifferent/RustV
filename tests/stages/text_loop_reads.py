# SPDX-License-Identifier: GPL-3.0-only
"""Check direct reads and snapshot semantics for text loop sources."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from module_examples import STAGES, SUFFIX


PROGRAM = r"""
use std text as t;

struct Record(text label);

fn points(Record row) -> list<int> {
    let mut values = list<int>();
    for i, cp in t.codepoints(row.label) {
        push(values, i);
        push(values, cp);
    }
    return values;
}

fn length(text raw) -> int {
    let mut count = 0;
    for code in t.iter_codepoints(raw) {
        if code == 0 { break; }
        count += 1;
    }
    return count;
}

fn fields(text raw) -> list<text> {
    let mut result = list<text>();
    for line in t.lines(raw) { push(result, line); }
    for index, line in t.iter_lines(raw) {
        if index == 0 { continue; }
        push(result, line);
    }
    for word in t.iter_words(raw) { push(result, word); }
    return result;
}

fn snapshot(text raw) -> list<text> {
    let mut value = raw;
    let mut result = list<text>();
    for line in t.lines(value) {
        push(result, line);
        value = "changed";
    }
    push(result, value);
    return result;
}

fn changing_field(Record initial) -> list<int> {
    let mut current = initial;
    let mut values = list<int>();
    for code in t.iter_codepoints(current.label) {
        current.label = "new";
        push(values, code);
    }
    return values;
}

fn nested(text raw) -> text {
    let rows = t.lines(raw);
    let mut value = "";
    for ch in t.lines(raw)[0] { text_append(value, ch); }
    return text_join([value, rows[1]], "|");
}
"""

HOST = r"""
fn main() {
    use rustv::*;
    let row = rv_Record("A雪🌱".into());
    assert_eq!(rv_points(row).into_vec(), [0, 65, 1, 0x96ea, 2, 0x1f331]);
    assert_eq!(rv_length("a🌱\0xyz".into()), 2);
    assert_eq!(rv_fields("one\r\n\n二　three\n".into()).into_vec(),
        ["one", "", "二　three", "", "二　three", "one", "二", "three"]);
    assert_eq!(rv_fields("".into()).into_vec(), Vec::<String>::new());
    assert_eq!(rv_snapshot("one\ntwo\nthree".into()).into_vec(), ["one", "two", "three", "changed"]);
    assert_eq!(rv_changing_field(rv_Record("A雪".into())).into_vec(), [65, 0x96ea]);
    assert_eq!(rv_nested("A雪\nB".into()), "A雪|B");
}
"""


def main():
    with TemporaryDirectory(prefix="RustV text loops ") as tmp:
        work = Path(tmp)
        source = work / "loops.rv"
        output = work / "loops.rs"
        source.write_text(PROGRAM, encoding="utf-8")
        for mode in ["emit-sync", "emit-module"]:
            previous = None
            for stage in STAGES:
                subprocess.run([stage, mode, source, "-o", output], check=True, timeout=30)
                body = output.read_text(encoding="utf-8")
                assert previous is None or body == previous
                previous = body
                assert "String::as_str(&p_row.p_label).chars()" in body
                assert "String::as_str(&p_raw).chars()" in body
                assert body.count("String::as_str(&p_raw).lines()") == 2
                assert "String::as_str(&p_raw).split_whitespace()" in body
                assert "rustv_modules::text::rv_iter_lines(" in body
                assert "rustv_modules::text::rv_lines(" in body
                assert "rustv_modules::text::rv_iter_codepoints(" in body
            if mode == "emit-sync":
                output.write_text(previous + HOST, encoding="utf-8")
                app = work / ("loops" + SUFFIX)
                subprocess.run(["rustc", "--edition=2021", output, "-o", app], check=True, timeout=90)
                subprocess.run([app], check=True, timeout=30)
        # A module using lazy iterators needs an Advance cursor, including
        # for unrelated text loops in the same module.
        source.write_text("use std iter;\n" + PROGRAM, encoding="utf-8")
        for stage in STAGES:
            subprocess.run([stage, "emit-sync", source, "-o", output], check=True, timeout=30)
            body = output.read_text(encoding="utf-8")
            assert "String::as_str(&p_row.p_label).chars()" not in body
            assert "rustv_modules::text::rv_iter_words(" in body
        output.write_text(body + HOST, encoding="utf-8")
        subprocess.run(["rustc", "--edition=2021", output, "-o", app], check=True, timeout=90)
        subprocess.run([app], check=True, timeout=30)
    print("Verified direct text loops, stable numbering, stored lists and mutable snapshots")


if __name__ == "__main__":
    main()
