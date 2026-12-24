# SPDX-License-Identifier: GPL-3.0-only
"""Regenerate host-name data from Unicode 18 UCD.zip and IdnaMappingTable.txt.

The inputs are under https://www.unicode.org/Public/18.0.0/ucd/ and
https://www.unicode.org/Public/18.0.0/idna/. See core/unicode/LICENSE.unicode.txt.
Normal builds embed the two tables and require no downloads.
"""
import argparse
import hashlib
from pathlib import Path
import struct
import zipfile

from unicode_tables import CORE, LIMIT, SHA256, records, trie

IDNA_SHA256 = "a03b1eb38032268c696406a83f0972d6a815acd2c8d4151d42ec0fda70ffced1"


def tables(ucd, mapping):
    # Low nibble is the bidirectional class. The second byte stores
    # joining type, virama and general category Mark. Unassigned scalars
    # are disallowed by the mapping table and never reach validation.
    data = bytearray(LIMIT * 4)
    classes = ("ON", "L", "R", "AL", "EN", "AN", "ES", "CS", "ET", "BN", "NSM")
    for points, (bidi,) in records(ucd, "extracted/DerivedBidiClass"):
        value = classes.index(bidi) if bidi in classes else 15
        data[4*points.start:4*points.stop:4] = bytes([value]) * len(points)
    for points, (kind,) in records(ucd, "extracted/DerivedJoiningType"):
        value = ("U", "T", "L", "R", "D", "C").index(kind)
        data[4*points.start+1:4*points.stop+1:4] = bytes([value]) * len(points)
    for points, fields in records(ucd, "UnicodeData"):
        for cp in points:
            if fields[1].startswith("M"):
                data[4*cp+1] |= 16
            if fields[2] == "9":
                data[4*cp+1] |= 8

    pool = bytearray()
    offsets = {}
    previous = 0
    for line in mapping.splitlines():
        record = line.partition("#")[0].strip()
        if not record:
            continue
        span, kind, *rest = (s.strip() for s in record.split(";"))
        ends = span.split("..")
        first, limit = int(ends[0], 16), int(ends[-1], 16) + 1
        if first != previous:
            raise ValueError("mapping table is incomplete")
        previous = limit
        # Nontransitional UTS #46 keeps deviations unchanged.
        status = {"valid": 0, "deviation": 0, "disallowed": 1, "ignored": 2, "mapped": 3}[kind]
        index = 0
        if status == 3:
            scalars = tuple(int(s, 16) for s in rest[0].split())
            if scalars not in offsets:
                offsets[scalars] = len(pool)
                pool.append(len(scalars))
                for cp in scalars:
                    pool.extend(cp.to_bytes(3, "little"))
            index = offsets[scalars]
        for cp in range(first, limit):
            data[4*cp] |= status << 4
            struct.pack_into("<H", data, 4*cp+2, index)
    if previous != LIMIT:
        raise ValueError("mapping table ends early")
    yield "idna", trie(bytes(data), 4)
    yield "mappings", pool


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ucd", type=Path)
    parser.add_argument("mapping", type=Path)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    for source, digest in ((args.ucd, SHA256), (args.mapping, IDNA_SHA256)):
        if hashlib.sha256(source.read_bytes()).hexdigest() != digest:
            parser.error(f"expected Unicode 18 {source.name} (SHA-256 {digest})")
    with zipfile.ZipFile(args.ucd) as ucd:
        for name, data in tables(ucd, args.mapping.read_text(encoding="utf-8")):
            output = CORE / "url" / f"url_{name}.bin"
            if args.write:
                output.write_bytes(data)
            elif not output.is_file() or output.read_bytes() != data:
                parser.error(f"outdated {output.name}")
            print(f"{output.name} ({len(data)} bytes)")


if __name__ == "__main__":
    main()
