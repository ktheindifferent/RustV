# SPDX-License-Identifier: GPL-3.0-only
"""Compare TOML queries, snapshots and edits with independent models."""
import json
from pathlib import Path
import random
import subprocess
import tempfile

from module_examples import ROOT, STAGES, SUFFIX

CLIENT = r'''
use std toml;
use std text;
use std json;
use std io;

fn main() -> result<unit> {
    let doc = toml.document("")?;
    let root = toml.query(".")?;
    while let some(line) = io.read_line()? {
        if text.starts_with(line, "[\"") {
            let request: list<text> = json.decode(line)?;
            let original = toml.document(request[0])?;
            let item = toml.query(request[1])?;
            let removed = toml.remove(original, item)?;
            let fragment = option_ok_or(toml.fragment(original, item), "missing fragment")?;
            let mut views = list<text>();
            let mut sources = list<text>();
            for snapshot in [original, removed, toml.document(fragment)?] {
                push(views, option_ok_or(toml.get_json(snapshot, root)?, "missing root")?);
                push(sources, toml.render(snapshot));
            }
            let dynamic = toml.parse(request[0])?;
            let decoded: json.Value = toml.decode(request[0])?;
            let fresh = [toml.encode(decoded)?, toml.encode_pretty(decoded)?];
            let results = [json.encode(dynamic), json.encode(toml.parse(fresh[0])?),
                json.encode(toml.parse(fresh[1])?)];
            print(json.encode_record([views, sources, results, fresh])?);
            continue;
        }
        match toml.query(line) {
            err(reason) { print(reason); }
            ok(target) {
                match toml.set_text(doc, target, "found") {
                    ok(updated) { print(option_unwrap_or(toml.get_json(updated, root)?, "-")); }
                    err(reason) { print(reason); }
                }
            }
        }
    }
    ok(())
}
'''


def cases():
    yield ".", "cannot replace a TOML document with a value"
    yield 'a' + '.b' * 127 + '.', 'TOML query exceeds 128 steps'
    for bad in ["", "[0]", ".a", "x[", "x[0", "x[]", "x[0 ]", "x[ 0]", "x[1.0]",
                "x[18446744073709551616]", "x.[0]", "x[0]y", "x.", "x..z", "x y", "♥",
                "a#b", 'a."b"c', '"unterminated', "'''", '"""""', '"\x7f"', "'\x01'",
                r'"\q"', r'"\/"', r'"\x0"', r'"\u000"', r'"\uD800"', r'"\uDFFF"',
                r'"\U00110000"', r'"\Uffffffff"', r"'\a'b'"]:
        yield bad, f"syntax error in query: {bad}"
    for index in ["0", "0000", "0123", "4294967295", "4294967296", str(2**64 - 1)]:
        yield f"a[{index}]", "numeric index into non-array"
    for key, value in [
        ('""', ''), ("''", ''), ("'a.b'", 'a.b'), ("'\\n'", '\\n'), ('"a\tb"', 'a\tb'),
        (r'"\b\t\n\f\r\e\"\\"', '\b\t\n\f\r\x1b"\\'), ("0-a_2", "0-a_2"),
        (r'"\u03bb\U0001F642"', 'λ🙂'), (r'"\u0000"', '\0'), (r'"\U0010ffff"', chr(0x10ffff)),
    ]:
        yield key, {value: "found"}
    for value in range(256):
        yield f'"\\x{value:02X}"', {chr(value): "found"}
    rng = random.Random(128)
    for _ in range(1500):
        tokens = []
        tree = "found"
        for _ in range(rng.randrange(1, 6)):
            key = "".join(rng.choices("Ab.1_[]# λ❄🙂'\\\"\n\t", k=rng.randrange(12)))
            tokens.append(json.dumps(key, ensure_ascii=False))
            tree = {key: tree}
        yield ".".join(reversed(tokens)), tree


def documents():
    """Generate TOML 1.0 documents with a separately constructed object model."""
    rng = random.Random(173)
    for _ in range(256):
        key = "".join(rng.choices("_.a.b# λ😃'\\\"\t\n", k=rng.randrange(14)))
        tag = json.dumps(key, ensure_ascii=False)
        values = [rng.randint(-(2**63), 2**63 - 1) for _ in range(rng.randint(1, 7))]
        tokens = [f"{n:_}" for n in values]
        pos = rng.randrange(len(values))
        path = f"job[1].data.{tag}[{pos}]"
        before = {"job": [{"data": True}, {"data": {key: values}, "x": -0.5}]}
        after = {"job": [{"data": True}, {"data": {key: values[:pos] + values[pos+1:]}, "x": -0.5}]}
        fragment = {"job": [{"data": {key: [values[pos]]}}]}
        end = rng.choice(("\n", "\r\n"))
        raw = end.join(("[[job]]", "data = true # first", "[[job]]",
                        f"data = {{ {tag} = [ " + (", # value" + end).join(tokens) + ", ] }",
                        "x = -5e-1")) + rng.choice(("", end))
        yield json.dumps([raw, path], ensure_ascii=False), [before, after, fragment]


def verify_documents(driver, program):
    samples = list(documents())
    data = "".join(line + "\n" for line, _ in samples).encode()
    output = subprocess.check_output([program], input=data, timeout=60).split(b"\n")
    assert output.pop() == b""
    try:
        import tomllib
    except ImportError:
        tomllib = None
    for (request, want), line in zip(samples, output, strict=True):
        views, sources, dynamic, fresh = json.loads(line)
        assert [json.loads(raw) for raw in dynamic] == [want[0]] * 3, (driver, request, dynamic)
        assert [json.loads(view) for view in views] == want, (driver, request, views)
        assert sources[0] == json.loads(request)[0]
        if tomllib is not None:
            assert [tomllib.loads(raw) for raw in fresh] == [want[0]] * 2, (driver, request, fresh)
            assert [tomllib.loads(raw) for raw in sources] == want, (driver, request, sources)
    return len(samples)



def test(folder):
    samples = list(cases())
    source = folder / "query.rv"
    program = folder / ("query" + SUFFIX)
    source.write_text(CLIENT, encoding="utf-8")
    data = "".join(path + "\n" for path, _ in samples).encode()
    for driver in STAGES:
        for name in ("toml_document", "toml_queries", "toml_records"):
            client = ROOT / f"tests/programs/formats/{name}.rv"
            subprocess.run([driver, "build", client, "-o", program], check=True, timeout=180)
            subprocess.run([program], check=True, timeout=30)
        subprocess.run([driver, "build", source, "-o", program], check=True, timeout=180)
        # Split only on LF. Keys include non-ASCII line separators.
        output = subprocess.check_output([program], input=data, timeout=60).split(b"\n")
        assert output.pop() == b""
        for (path, want), line in zip(samples, output, strict=True):
            found = json.loads(line) if line.startswith(b"{") else line.rstrip(b"\r").decode()
            assert found == want, (driver.name, path, want, found)
        count = verify_documents(driver, program)
        print(driver.name, len(samples), "TOML queries and", count, "generated documents passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        test(Path(tmp).resolve())
