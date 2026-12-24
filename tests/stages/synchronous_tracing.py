# SPDX-License-Identifier: GPL-3.0-only
"""Compare the generated embedded tracing module with an independent JSON decoder."""

import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from module_examples import STAGES, SUFFIX


SOURCE = """
use std tracing as tr;

fn lines(text name, int start) -> result<list<text>> {
    let rules = tr.filter("off,db=info")?;
    let mut fields = map<text, text>();
    put(fields, name, "value");
    let root = tr.span(1, none(), "db", "INFO", name, start, fields)?;
    let child = tr.span(2, some(root), "db::write", "debug", "inner", start, fields)?;
    if is_some(tr.open(rules, child)) { return err("unfiltered child"); }
    let event = tr.event(rules, some(child), "db", "warn", name, start, fields)?;
    let updated = tr.record(root, "key", name);
    let end = tr.close(rules, updated, start + 1)?;
    return ok([option_ok_or(tr.open(rules, root), "open")?,
               option_ok_or(event, "event")?, option_ok_or(end, "close")?]);
}
"""

HOST = r"""
fn main() {
    let mut name = String::from("snow 雪 \"\\");
    for i in 0..=31 { name.push(char::from(i)); }
    for line in rustv::rv_lines(name, u64::MAX - 1).unwrap().into_vec() {
        println!("{line}");
    }
}
"""


def main():
    with TemporaryDirectory(prefix="RustV trace ") as tmp:
        work = Path(tmp)
        source = work / "trace.rv"
        source.write_text(SOURCE, encoding="utf-8")
        emitted = work / "trace.rs"
        previous = None
        for stage in STAGES:
            subprocess.run([stage, "emit-sync", source, "-o", emitted], check=True, timeout=60)
            code = emitted.read_text(encoding="utf-8")
            assert previous is None or previous == code
            previous = code
        emitted.write_text(previous + HOST, encoding="utf-8")
        program = work / ("trace" + SUFFIX)
        subprocess.run(["rustc", "--edition=2021", "-Dwarnings", "-Coverflow-checks=yes",
                        emitted, "-o", program], check=True, timeout=120)
        data = subprocess.check_output([program], timeout=20)
        a, b, c = [json.loads(line) for line in data.splitlines()]
        name = 'snow 雪 "\\' + "".join(map(chr, range(32)))
        at = (1 << 64) - 2
        fields = {name: "value"}
        assert a == dict(kind="open", span=1, parent=0, at=at, target="db", level="info",
                         name=name, fields=fields)
        assert b == dict(kind="event", at=at, target="db", level="warn", span=2,
                         message=name, fields=fields)
        assert c == dict(a, kind="close", duration=1, at=at + 1, fields=dict(fields, key=name))
        print("Embedded spans, filtering, JSON controls and 64-bit timestamps passed")


if __name__ == "__main__":
    main()
