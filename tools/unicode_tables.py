# SPDX-License-Identifier: GPL-3.0-only
"""Regenerate RustV Unicode properties from a local copy of the Unicode Character Database.

Download https://www.unicode.org/Public/18.0.0/ucd/UCD.zip and pass its
path as the only argument to check the tables. Add --write to update them.
Normal builds embed the checked-in data and never run this generator.
"""
import argparse
import hashlib
from pathlib import Path
import struct
import zipfile

VERSION = "18.0.0"
SHA256 = "7b3e555514060b92290d154f53655c5eb0fa62b16eb04c03434ff72d1a66a0d8"
LIMIT = 0x110000
CORE = Path(__file__).resolve().parents[1] / "core"


def records(ucd, name):
    for line in ucd.read(name + ".txt").decode("utf-8").splitlines():
        body = line.partition("#")[0].strip()
        if not body:
            continue
        bounds, *fields = [s.strip() for s in body.split(";")]
        ends = bounds.split("..")
        yield range(int(ends[0], 16), int(ends[-1], 16) + 1), fields


def trie(data, size=1):
    """Index scalar bits 20..12, 11..6 and 5..0 with shared blocks.

    Directory entries are little-endian 16-bit offsets in units of 64
    bytes, so the format is identical on every target.
    """
    if len(data) != size * LIMIT:
        raise ValueError("invalid Unicode table size")
    directory = 2 * (LIMIT >> 12)
    result = bytearray((directory + 63) // 64 * 64)
    offsets = {}

    def intern(block):
        if block not in offsets:
            offsets[block] = len(result) // 64
            result.extend(block)
        return offsets[block]

    for index in range(LIMIT >> 12):
        start = index * size * 4096
        pages = [intern(data[i:i + 64 * size])
                 for i in range(start, start + size * 4096, size * 64)]
        branch = intern(struct.pack("<64H", *pages))
        struct.pack_into("<H", result, index * 2, branch)
    return result


def graphemes(ucd):
    # Low four bits give Grapheme_Cluster_Break. Bits 4..5 give
    # Indic_Conjunct_Break, and bit 6 marks Extended_Pictographic.
    kinds = ("Other", "CR", "LF", "Control", "Extend", "ZWJ", "SpacingMark",
             "Prepend", "Regional_Indicator", "L", "V", "T", "LV", "LVT")
    data = bytearray(LIMIT)
    for points, (name,) in records(ucd, "auxiliary/GraphemeBreakProperty"):
        data[points.start:points.stop] = bytes([kinds.index(name)]) * len(points)
    for points, fields in records(ucd, "DerivedCoreProperties"):
        if fields[0] == "InCB":
            value = ("None", "Consonant", "Extend", "Linker").index(fields[1])
            for cp in points:
                data[cp] |= value << 4
    for points, (name,) in records(ucd, "emoji/emoji-data"):
        if name == "Extended_Pictographic":
            for cp in points:
                data[cp] |= 64
    return trie(bytes(data))


def words(ucd):
    # The first byte holds Word_Break and two flags. The second byte
    # holds Sentence_Break. Both APIs filter on Alphabetic or Number.
    word = ("Other", "CR", "LF", "Newline", "Extend", "Format", "ZWJ",
            "WSegSpace", "ALetter", "Hebrew_Letter", "Numeric", "Katakana",
            "ExtendNumLet", "Single_Quote", "Double_Quote", "MidNumLet",
            "MidLetter", "MidNum", "Regional_Indicator")
    sentence = ("Other", "CR", "LF", "Sep", "Extend", "Format", "Sp", "Lower",
                "Upper", "OLetter", "Numeric", "ATerm", "STerm", "Close", "SContinue")
    data = bytearray(2 * LIMIT)
    for index, (label, names) in enumerate((("Word", word), ("Sentence", sentence))):
        for points, (name,) in records(ucd, f"auxiliary/{label}BreakProperty"):
            for cp in points:
                data[cp * 2 + index] = names.index(name)
    for points, fields in records(ucd, "DerivedCoreProperties"):
        if fields[0] == "Alphabetic":
            for cp in points:
                data[cp * 2] |= 32
    for points, (kind,) in records(ucd, "extracted/DerivedGeneralCategory"):
        if kind.startswith("N"):
            for cp in points:
                data[cp * 2] |= 32
    for points, (kind,) in records(ucd, "emoji/emoji-data"):
        if kind == "Extended_Pictographic":
            for cp in points:
                data[cp * 2] |= 64
    return trie(bytes(data), 2)


def widths(ucd):
    # East Asian Width supplies the full-width forms and the ambiguous
    # characters. The SDK also treats ambiguous line breaks as wide in
    # CJK text, excluding letters and modifier symbols.
    wide = set()
    ambiguous = {0x387}
    for points, (kind,) in records(ucd, "EastAsianWidth"):
        if kind in ("F", "W"):
            wide.update(points)
        elif kind == "A":
            ambiguous.update(points)
    for points, (kind,) in records(ucd, "LineBreak"):
        if kind == "AI":
            ambiguous.update(points)
    for points, fields in records(ucd, "UnicodeData"):
        parts = fields[4].split()
        if len(parts) == 2 and parts[1] == "0338" and int(parts[0], 16) in ambiguous:
            ambiguous.add(points.start)
    marks = set()
    for points, (kind,) in records(ucd, "extracted/DerivedGeneralCategory"):
        if kind.startswith("L") or kind == "Sk":
            ambiguous.difference_update(points)
        if kind.startswith("M"):
            marks.update(points)

    # Zero-width selectors, combining marks, non-leading Hangul jamo and
    # prepended controls. Some visible fillers and Khmer symbols have
    # explicit widths in the RustV column model.
    zero = {0x605, 0x70f, 0x890, 0x891, 0x8e2, 0xa8fa}
    ignorable = set()
    for points, fields in records(ucd, "DerivedCoreProperties"):
        if fields[0] in ("Default_Ignorable_Code_Point", "Grapheme_Extend"):
            zero.update(points)
        if fields[0] == "Default_Ignorable_Code_Point":
            ignorable.update(points)
    for points, (kind,) in records(ucd, "HangulSyllableType"):
        if kind in ("V", "T"):
            zero.update(points)
    prepend = set()
    for points, (kind,) in records(ucd, "auxiliary/GraphemeBreakProperty"):
        if kind == "Prepend":
            prepend.update(points)
    for points, (kind,) in records(ucd, "PropList"):
        if kind == "Prepended_Concatenation_Mark":
            prepend.difference_update(points)
    zero.update(prepend)
    data = bytearray([5, 0]) * LIMIT
    for cp in ambiguous:
        data[cp * 2] = 9
    for cp in wide:
        data[cp * 2] = 10
    for cp in zero:
        data[cp * 2] = 0
    for cp in (0x2d7f, 0xff9e, 0xff9f):
        data[cp * 2] = 5
    for cp in (0x115f, 0x17a4):
        data[cp * 2] = 10
    data[0x17d8 * 2] = 15

    # Additional context inside a cluster can change the scalar width.
    for points, (kind,) in records(ucd, "emoji/emoji-data"):
        if kind in ("Emoji_Presentation", "Emoji_Modifier_Base"):
            for cp in points:
                data[cp * 2] |= 16 if kind == "Emoji_Presentation" else 32
    for line in ucd.read("emoji/emoji-variation-sequences.txt").decode("utf-8").splitlines():
        row = line.partition("#")[0].strip()
        if row:
            cp, selector = (int(item, 16) for item in row.split(";")[0].split())
            if selector == 0xfe0f:
                data[2 * cp] |= 64
            elif data[2 * cp] & 16 and not 0x1f200 <= cp <= 0x1f2ff:
                data[2 * cp] |= 128
    for cp in ignorable & marks:
        data[cp * 2 + 1] = 1
    for points, (kind,) in records(ucd, "extracted/DerivedCombiningClass"):
        if int(kind) > 1:
            for cp in points:
                data[cp * 2 + 1] |= 2
    return trie(bytes(data), 2)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ucd", type=Path)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    if hashlib.sha256(args.ucd.read_bytes()).hexdigest() != SHA256:
        parser.error(f"expected Unicode {VERSION} UCD.zip (SHA-256 {SHA256})")
    with zipfile.ZipFile(args.ucd) as ucd:
        for name, generate in (("graphemes", graphemes), ("words", words), ("widths", widths)):
            table = generate(ucd)
            output = CORE / f"unicode_{name}.bin"
            if args.write:
                output.write_bytes(table)
            elif not output.is_file() or output.read_bytes() != table:
                parser.error(f"outdated {output.name}")
            print(f"Unicode {VERSION} {name} ({len(table)} bytes)")


if __name__ == "__main__":
    main()
