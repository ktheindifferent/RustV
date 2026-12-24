# SPDX-License-Identifier: GPL-3.0-only
"""Generate the scalar range index used by RustV's regular expression engine.

Use https://www.unicode.org/Public/zipped/16.0.0/UCD.zip with --write
to update the index. Omit --write to verify the checked-in copy. Normal
SDK builds only need the table. See core/unicode/LICENSE.unicode.txt.
"""

import argparse
from collections import defaultdict
import hashlib
from pathlib import Path
import struct
from zipfile import ZipFile

VERSION = "16.0.0"
SHA256 = "c86dd81f2b14a43b0cc064aa5f89aa7241386801e35c59c7984e579832634eb2"
DEST = Path(__file__).resolve().parents[1] / "core/regex/unicode_regex.bin"
LIMIT = 0x110000


def rows(ucd, file):
    for line in ucd.read(file + ".txt").decode("utf-8").splitlines():
        body = line.partition("#")[0].strip()
        if body:
            yield [part.strip() for part in body.split(";")]


def ranges(ucd, file):
    for bounds, name, *_ in rows(ucd, file):
        pair = bounds.split("..")
        yield int(pair[0], 16), int(pair[-1], 16), name


def merge(runs):
    result = []
    for a, b in sorted(runs):
        if result and a <= result[-1][1] + 1:
            result[-1] = result[-1][0], max(b, result[-1][1])
        else:
            result.append((a, b))
    return result


def subtract(runs, cuts):
    result = []
    i = 0
    for a, b in merge(runs):
        while i < len(cuts) and cuts[i][0] <= b:
            start, end = cuts[i]
            if start > a:
                result.append((a, start - 1))
            a = max(a, end + 1)
            if end > b:
                break
            i += 1
        if a <= b:
            result.append((a, b))
    return result


def aliases(ucd):
    names = {}
    values = {}
    for members in rows(ucd, "PropertyAliases"):
        for name in members:
            names[name] = members
    for group, *members in rows(ucd, "PropertyValueAliases"):
        for name in members:
            values[group.lower(), name] = members
    return names, values


def classes(ucd):
    _, aliases_by_value = aliases(ucd)
    result = defaultdict(list)
    for a, b, short in ranges(ucd, "extracted/DerivedGeneralCategory"):
        keys = [short, short[0]]
        if short in ("Lu", "Lt", "Ll"):
            keys.append("LC")
        for key in keys:
            result["gc", aliases_by_value["gc", key][1]].append((a, b))
    for file in ("PropList", "DerivedCoreProperties", "extracted/DerivedBinaryProperties",
                 "emoji/emoji-data"):
        for a, b, name in ranges(ucd, file):
            result["bin", name].append((a, b))

    for a, b, name in ranges(ucd, "Scripts"):
        result["sc", name].append((a, b))
    # Script_Extensions replaces the singleton script on explicit ranges.
    # A character may then belong to several scripts at once.
    cuts = []
    for a, b, names in ranges(ucd, "ScriptExtensions"):
        cuts.append((a, b))
        for key in names.split():
            result["scx", aliases_by_value["sc", key][1]].append((a, b))
    cuts = merge(cuts)
    for (group, name), runs in list(result.items()):
        if group == "sc":
            result["scx", name].extend(subtract(runs, cuts))

    for group, file in (("gcb", "GraphemeBreakProperty"), ("sb", "SentenceBreakProperty"),
                        ("wb", "WordBreakProperty")):
        for a, b, name in ranges(ucd, "auxiliary/" + file):
            result[group, name].append((a, b))
    for a, b, name in ranges(ucd, "DerivedAge"):
        result["age", aliases_by_value["age", name][1]].append((a, b))
    for prop in [("bin", "Alphabetic"), ("gc", "Mark"), ("gc", "Decimal_Number"),
                 ("gc", "Connector_Punctuation"), ("bin", "Join_Control")]:
        result["special", "word"].extend(result[prop])
    sets = {key: subtract(runs, [(0xD800, 0xDFFF)]) for key, runs in result.items()}
    return {key: runs for key, runs in sets.items() if runs}


def folds(ucd):
    # Common and simple mappings pair a scalar with its single-scalar
    # fold. A class also includes the other letters with that fold.
    buckets = defaultdict(set)
    for code, status, mapped, *_ in rows(ucd, "CaseFolding"):
        if status in ("C", "S"):
            target = int(mapped, 16)
            buckets[target].update((int(code, 16), target))
    return {code: sorted(group - {code}) for group in buckets.values() for code in group}


def normalized(name):
    return name.lower().translate(str.maketrans("", "", " _-"))


def index(ucd, sets):
    names, values = aliases(ucd)
    fields = {name.lower(): parts for name, parts in names.items()}
    scalars = [(0, 0xD7FF), (0xE000, LIMIT - 1)]
    special = {"ASCII": [(0, 127)], "Any": scalars,
               "Assigned": subtract(scalars, sets["gc", "Unassigned"])}
    table = {}

    def add(key, runs):
        key = normalized(key)
        if key in table:
            assert table[key] == runs, key
        table[key] = runs

    # Age includes all earlier versions. Sort by numeric release, since
    # textual ordering would place the 10.0 characters ahead of 2.0.
    previous = []
    cumulative = {}
    versions = [name for group, name in sets if group == "age"]
    for version in sorted(versions, key=lambda v: tuple(map(int, v[1:].split("_")))):
        previous = merge(previous + sets["age", version])
        cumulative[version] = previous

    for (group, name), runs in sorted(sets.items()):
        if group == "special":
            continue
        if group == "bin":
            # Indic_Conjunct_Break has enumerated values. It isn't a binary
            # property even though its ranges appear in DerivedCoreProperties.
            if name != "InCB":
                for alias in names[name]:
                    add(alias, runs)
            continue
        if group == "age":
            runs = cumulative[name]
        for alias in values["sc" if group == "scx" else group, name]:
            if group in ("sc", "gc"):
                add(alias, runs)
            for label in fields[group]:
                add(label + "=" + alias, runs)
    for name, runs in special.items():
        add(name, runs)
        for label in fields["gc"]:
            add(label + "=" + name, runs)
    return table


def varint(value):
    assert 0 <= value < 1 << 21
    while value >= 128:
        yield 128 | (value & 127)
        value >>= 7
    yield value


def encoded(runs):
    data = bytearray()
    pos = 0
    for start, end in runs:
        data.extend(varint(start - pos))
        data.extend(varint(end - start))
        pos = end + 1
    return bytes(data)


def pack(ucd):
    sets = classes(ucd)
    table = index(ucd, sets)
    word = sets["special", "word"]
    pairs = [(src, dst) for src, group in sorted(folds(ucd).items()) for dst in group]
    # Boundaries and simple folds need random access. Use pairs of 24-bit
    # integers, sorted by source. General properties are decoded once per
    # class, so those ranges can use variable-length gaps and lengths.
    word_at = 20 + len(table) * 10
    pairs_at = word_at + len(word) * 6
    header = struct.pack("<IIIII", len(table), word_at, len(word), pairs_at, len(pairs))
    result = bytearray(header) + bytearray(len(table) * 10)
    for first, second in word + pairs:
        result.extend(first.to_bytes(3, "little"))
        result.extend(second.to_bytes(3, "little"))
    seen = {}
    for i, (name, ranges) in enumerate(sorted(table.items())):
        code = encoded(ranges)
        if code not in seen:
            seen[code] = len(result)
            result.extend(code)
        struct.pack_into("<IIH", result, 20 + i * 10, len(result), seen[code], len(ranges))
        result.extend(name.encode("ascii") + b"\0")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    if hashlib.sha256(args.archive.read_bytes()).hexdigest() != SHA256:
        parser.error(f"expected the Unicode {VERSION} UCD.zip")
    with ZipFile(args.archive) as ucd:
        data = pack(ucd)
    if args.write:
        DEST.write_bytes(data)
    if DEST.read_bytes() != data:
        raise SystemExit(f"stale regular expression tables in {DEST}")
    print(f"Verified {len(data)} bytes of Unicode {VERSION} regular expression data")


if __name__ == "__main__":
    main()
