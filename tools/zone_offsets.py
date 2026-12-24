#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Keep the same IANA 2025b UTC transitions as the previous SDK.

This maintenance tool consumes the pinned input locally. Normal builds only
read the compact data file. Preserve the upstream notice in LICENSE.zones.txt.
"""

import argparse
import hashlib
from pathlib import Path
import re
import struct
import tarfile


ROOT = Path(__file__).resolve().parents[1]
PIN = "a6139a8597ed92cf816dfb33f5dd6cf0bb93a6adc938f11039f371bc5bcd26c3"
PREFIX = "chrono-tz-0.10.4/"
RECORD = struct.Struct("<IHHI")
CHANGE = struct.Struct("<qi")


def read_zones(path):
    if hashlib.sha256(path.read_bytes()).hexdigest() != PIN:
        raise ValueError("expected chrono-tz 0.10.4 from the previous SDK")
    with tarfile.open(path) as archive:
        raw = archive.extractfile(PREFIX + "src/prebuilt/timezones.rs").read().decode()
    names = dict(re.findall(r'Tz::(\w+) => "([^"]+)"', raw))
    zones = {}
    for key, body, utc, dst in re.findall(
        r"Tz::(\w+) => \{\s+const REST: [^=]+= &\[(.*?)\];\s+"
        r"FixedTimespanSet \{\s+first: FixedTimespan \{\s+"
        r"utc_offset: (-?\d+),\s+dst_offset: (-?\d+),",
        raw, flags=re.S
    ):
        changes = [(-(1 << 63), int(utc) + int(dst))]
        records = re.findall(
            r"\((-?\d+), FixedTimespan \{ utc_offset: (-?\d+), dst_offset: (-?\d+),", body
        )
        for stamp, base, extra in records:
            second, offset = int(stamp), int(base) + int(extra)
            if second <= changes[-1][0]:
                raise ValueError(f"unordered transitions in {key}")
            if offset != changes[-1][1]:
                changes.append((second, offset))
        if body.count("FixedTimespan") != len(records):
            raise ValueError(f"invalid zone in {key}")
        zones[names[key]] = changes
    if len(names) != 597 or len(zones) != len(names):
        raise ValueError(f"expected all zone names, found {len(zones)} of {len(names)}")
    return zones


def pack(zones):
    # Sorted directory, ASCII names and shared transition sequences. Each
    # sequence starts at i64::MIN. Equal offsets need just one record.
    directory = bytearray(struct.pack("<I", len(zones)))
    start = len(directory) + len(zones) * RECORD.size
    data = bytearray()
    offsets = {}
    for name, changes in sorted(zones.items()):
        block = b"".join(CHANGE.pack(*change) for change in changes)
        if block not in offsets:
            offsets[block] = start + len(data)
            data.extend(block)
        directory.extend(RECORD.pack(start + len(data), len(name), len(changes), offsets[block]))
        data.extend(name.encode("ascii"))
    return bytes(directory + data)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--output", type=Path, default=ROOT / "core/time/zone_offsets.bin")
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    zones = read_zones(args.archive)
    table = pack(zones)
    if args.write:
        args.output.write_bytes(table)
    if args.output.read_bytes() != table:
        raise ValueError("regenerate the zone offset table with --write")
    print(len(zones), "zones and aliases,", len(table), "bytes")


if __name__ == "__main__":
    main()
