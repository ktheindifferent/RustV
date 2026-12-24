# SPDX-License-Identifier: GPL-3.0-only
"""Check casing, normalization, raw boundaries and public results against Unicode test data."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import zipfile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from unicode_tables import SHA256, VERSION, records

EMOJI_SHA256 = "8f3735cda1f92a779d78af67cf86066bb1f07143dc22f2ac29394d9bc57ab21a"


def emoji_cases(data):
    for number, line in enumerate(data.decode("utf-8").splitlines(), 1):
        body = line.partition("#")[0].strip()
        if not body:
            continue
        codes, kind = body.split(";")
        yield {"line": number, "value": "".join(chr(int(cp, 16)) for cp in codes.split()),
               "wide": kind.strip() in ("fully-qualified", "component")}


def normalization_cases(archive):
    text = archive.read("NormalizationTest.txt").decode("utf-8")
    for number, line in enumerate(text.splitlines(), 1):
        body = line.partition("#")[0].strip()
        if not body or body.startswith("@"):
            continue
        values = ["".join(chr(int(cp, 16)) for cp in field.split())
                  for field in body.removesuffix(";").split(";")]
        assert len(values) == 5, number
        yield {"line": number, "values": values}


def alphanumeric(archive):
    # The host Python can use an older Unicode version.
    chars = set()
    for points, fields in records(archive, "DerivedCoreProperties"):
        if fields[0] == "Alphabetic":
            chars.update(map(chr, points))
    for points, (name,) in records(archive, "extracted/DerivedGeneralCategory"):
        if name.startswith("N"):
            chars.update(map(chr, points))
    return chars


def case_changes(archive):
    # Default full mappings. Keep the test independent of table packing
    # and of the Unicode version used by the local Python interpreter.
    pairs = {}
    for points, row in records(archive, "UnicodeData"):
        if row[11] or row[12]:
            cp = points.start
            pairs[cp] = [chr(int(row[i], 16)) if row[i] else chr(cp) for i in (12, 11)]
    for points, row in records(archive, "SpecialCasing"):
        if not row[3]:
            pairs[points.start] = ["".join(chr(int(word, 16)) for word in row[i].split()) for i in (0, 2)]
    return [dict(code=cp, lower=lo, upper=up) for cp, (lo, up) in sorted(pairs.items())]


def alphabet_ranges(chars):
    ranges = []
    for cp in sorted(map(ord, chars)):
        if not ranges or ranges[-1]["end"] < cp:
            ranges.append(dict(start=cp, end=cp + 1))
        else:
            ranges[-1]["end"] += 1
    return ranges


def breaks(archive, kind, chars):
    data = archive.read(f"auxiliary/{kind}BreakTest.txt").decode("utf-8")
    samples = []
    for number, line in enumerate(data.splitlines(), 1):
        tokens = line.partition("#")[0].split()
        if not tokens:
            continue
        assert tokens[0] == tokens[-1] == "÷" and len(tokens) % 2 == 1
        parts = []
        for mark, code in zip(tokens[::2], tokens[1::2]):
            if mark == "÷":
                parts.append("")
            parts[-1] += chr(int(code, 16))
        kept = [part for part in parts if not chars.isdisjoint(part)] if kind != "Grapheme" else []
        if kind == "Sentence":
            kept = [part.strip() for part in kept]
        samples.append({"line": number, "parts": parts, "kept": kept})
    return samples


PROGRAM = """use std unicode as u;
use std text;
use std json;

json struct Sample(int line, list<text> parts, list<text> kept);
json struct Emoji(int line, text value, bool wide);
json struct Forms(int line, list<text> values);
json struct Letters(int start, int end);
json struct Change(int code, text lower, text upper);
json struct Tests(list<Letters> alphabet, list<Change> changes,
                  list<Sample> graphemes, list<Sample> words, list<Sample> sentences,
                  list<Emoji> emoji, list<Forms> normalization);

fn positions(list<text> parts) -> list<(int, int)> {
    let mut spans = list<(int, int)>();
    let mut pos = 0;
    for part in parts {
        let end = pos + text.byte_len(part);
        push(spans, (pos, end));
        pos = end;
    }
    spans
}

fn check_case(list<Letters> alphabet, list<Change> changes) -> result<unit> {
    let mut span = 0;
    let mut next = 0;
    for cp in 0..0x110000 {
        if cp >= 0xd800 && cp < 0xe000 { continue; }
        if span < list_len(alphabet) && cp == alphabet[span].end { span += 1; }
        let expected = span < list_len(alphabet) && cp >= alphabet[span].start;
        if text.is_alphanumeric(cp) != expected { return err(f"alphanumeric at {cp}"); }
        let value = option_unwrap_or(text.from_codepoint(cp), "");
        if next < list_len(changes) && cp == changes[next].code {
            let row = changes[next];
            if text.upper(value) != row.upper || text.lower(value) != row.lower ||
                [for c in text.iter_uppercase(value) { c }] != text.codepoints(row.upper) ||
                [for c in text.iter_lowercase(value) { c }] != text.codepoints(row.lower) {
                return err(f"case mapping at {cp}");
            }
            next += 1;
        } else if text.lower(value) != value || text.upper(value) != value {
            return err(f"unexpected case change at {cp}");
        }
    }
    if next != list_len(changes) { return err("unvisited case mappings"); }
    ok(())
}

fn main() -> result<unit> {
    let tests = json.decode::<Tests>(embed_text("cases.json"))?;
    check_case(tests.alphabet, tests.changes)?;
    for sample in tests.graphemes {
        let value = text_join(sample.parts, "");
        if u.graphemes(value) != sample.parts || u.count(value) != list_len(sample.parts) ||
           [for part in u.iter_graphemes(value) { part }] != sample.parts {
            return err(f"GraphemeBreakTest line {sample.line}");
        }
        let mut pos = 0;
        for i, part in sample.parts {
            if u.at(value, i) != some(part) || u.slice(value, i, i + 1) != some(part) ||
               u.index(value, pos) != some(i) || u.offset(value, i) != some(pos) {
                return err(f"GraphemeBreakTest line {sample.line} at byte {pos}");
            }
            pos += text.byte_len(part);
        }
        if u.offset(value, list_len(sample.parts)) != some(pos) {
            return err(f"GraphemeBreakTest line {sample.line} at end");
        }
    }
    for sample in tests.words {
        let value = text_join(sample.parts, "");
        let input = text.view(value);
        let spans = u.word_spans(value);
        if _word_spans(input, true) != positions(sample.parts) ||
           u.words(value) != sample.kept || list_len(spans) != list_len(sample.kept) ||
           [for view in u.word_views(input) { text.view_text(view) }] != sample.kept {
            return err(f"WordBreakTest line {sample.line}");
        }
        for i, (start, end) in spans {
            if text.get_range(value, start, some(end), false) != some(sample.kept[i]) {
                return err(f"WordBreakTest line {sample.line} at byte {start}");
            }
        }
    }
    for sample in tests.sentences {
        let value = text_join(sample.parts, "");
        if _sentence_spans(text.view(value), true) != positions(sample.parts) ||
           u.sentences(value) != sample.kept {
            return err(f"SentenceBreakTest line {sample.line}");
        }
    }
    for item in tests.emoji {
        let value = item.value;
        let columns = u.width(value);
        if u.count(value) != 1 || columns == 0 ||
           u.truncate(value, columns - 1) != "" || u.truncate(value, columns) != value ||
           (item.wide && (columns != 2 || u.width_cjk(value) != 2)) {
            return err(f"emoji-test line {item.line}");
        }
    }
    for sample in tests.normalization {
        let values = sample.values;
        // UAX #15 conformance invariants for source, NFC, NFD, NFKC and NFKD.
        for i, value in values {
            for j, form in ["NFC", "NFD", "NFKC", "NFKD"] {
                let target = if i >= 3 && j < 2 { j + 3 } else { j + 1 };
                let expected = values[target];
                if u.normalize(value, form)? != expected ||
                   u.is_normalized(value, form)? != (value == expected) {
                    return err(f"NormalizationTest line {sample.line} column {i + 1} {form}");
                }
            }
            if u.equivalent(value, values[0]) != (i < 3 || values[2] == values[4]) {
                return err(f"NormalizationTest line {sample.line} column {i + 1} equivalence");
            }
        }
    }
    ok(())
}
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ucd", type=Path)
    parser.add_argument("compiler", type=Path, nargs="?", default=ROOT / "build/rustv1")
    parser.add_argument("--emoji", type=Path, help="also check Unicode emoji-test.txt")
    args = parser.parse_args()
    if hashlib.sha256(args.ucd.read_bytes()).hexdigest() != SHA256:
        parser.error(f"expected Unicode {VERSION} UCD.zip")
    with zipfile.ZipFile(args.ucd) as archive:
        chars = alphanumeric(archive)
        data = {kind.lower() + "s": breaks(archive, kind, chars)
                for kind in ("Grapheme", "Word", "Sentence")}
        data["alphabet"] = alphabet_ranges(chars)
        data["changes"] = case_changes(archive)
        data["normalization"] = list(normalization_cases(archive))
    data["emoji"] = []
    if args.emoji:
        raw = args.emoji.read_bytes()
        if hashlib.sha256(raw).hexdigest() != EMOJI_SHA256:
            parser.error(f"expected Unicode {VERSION} emoji-test.txt")
        data["emoji"] = list(emoji_cases(raw))
    with TemporaryDirectory(dir=ROOT / "build") as tmp:
        work = Path(tmp)
        (work / "cases.json").write_text(json.dumps(data), encoding="utf-8")
        source = work / "suite.rv"
        source.write_text(PROGRAM, encoding="utf-8")
        helpers = [ROOT / f"core/unicode/unicode_{part}.rv"
                   for part in ("properties", "grapheme", "words", "sentences")]
        subprocess.run([args.compiler, "run", source, *helpers], check=True, timeout=180)
    labels = {"alphabet": "alphanumeric ranges", "changes": "case mappings",
              "normalization": "normalization rows", "emoji": "emoji sequences"}
    counts = ", ".join(f"{len(samples):,} {labels.get(name, name)}"
                       for name, samples in data.items() if samples)
    print(f"Unicode {VERSION} passed checks for 1,112,064 scalars, {counts}")


if __name__ == "__main__":
    main()
