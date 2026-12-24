#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Build the compact grammar data consumed by the RustV syntax engine.

Read the generated tables from a pinned grammar archive. Nothing from the
archive is built, imported or executed. The runtime needs only the tables.
"""
import argparse
import ast
from functools import lru_cache
import hashlib
from pathlib import Path
import re
from struct import pack, pack_into
import tarfile

ROOT = Path(__file__).resolve().parents[1]
# Version, SHA-256 and the parser's path within the package.
SOURCES = {
    "java": ("tree-sitter-java-0.23.5", "0aa6cbcdc8c679b214e616fd3300da67da0e492e066df01bcf5a5921a71e90d6", "src/parser.c"),
    "go": ("tree-sitter-go-0.23.4", "b13d476345220dbe600147dd444165c5791bf85ef53e28acbedd46112ee18431", "src/parser.c"),
    "c": ("tree-sitter-c-0.24.2", "a9b2eb57a55fed6b00812912e730b7a275cf4fe98bfd6a5d76263d4438371728", "src/parser.c"),
    "cpp": ("tree-sitter-cpp-0.23.4", "df2196ea9d47b4ab4a31b9297eaa5a5d19a0b121dceb9f118f6790ad0ab94743", "src/parser.c"),
    "rust": ("tree-sitter-rust-0.24.2", "439e577dbe07423ec2582ac62c7531120dbfccfa6e5f92406f93dd271a120e45", "src/parser.c"),
    "javascript": ("tree-sitter-javascript-0.23.1", "bf40bf599e0416c16c125c3cec10ee5ddc7d1bb8b0c60fa5c4de249ad34dc1b1", "src/parser.c"),
    "typescript": ("tree-sitter-typescript-0.23.2", "6c5f76ed8d947a75cc446d5fccd8b602ebf0cde64ccf2ffa434d873d7a575eff", "typescript/src/parser.c"),
    "tsx": ("tree-sitter-typescript-0.23.2", "6c5f76ed8d947a75cc446d5fccd8b602ebf0cde64ccf2ffa434d873d7a575eff", "tsx/src/parser.c"),
    "python": ("tree-sitter-python-0.23.6", "3d065aaa27f3aaceaf60c1f0e0ac09e1cb9eb8ed28e7bcdaa52129cffc7f4b04", "src/parser.c"),
}

# SHA-256 of each packed table as shipped in core/.
TABLES = {
    "java": "3f819e8fc602bb8a8775719fdd85114e3bbc443e7eea8dbc4211e07c92366cf9",
    "go": "4e42094e2a0e34cc54538e85ef2881fa6039fa64aba5ec9096a27ba8f4ccf863",
    "c": "2836744efee562035d9993fdcac557da3a3523f0a0c5f8cbfc0ce1a38d5ba033",
    "cpp": "010dd987a47203fe45f7cafeff77a83442de68f6f409334254ac3f6e47c30f6f",
    "rust": "4930ead92f42ecc322966869c90776904db4bb258dfb7895b55c4f952b345dd6",
    "javascript": "d4175e33fef58d1682d2262b1892515f82b479dd77532f52c91c1371dab54a7e",
    "typescript": "ce8e8b8ff8ccffd43155dcf4a1d4d3a7b6d9232a921e4d65eb4bbd46e987205b",
    "tsx": "d86f2d807fb2f4297c791915de0bcce2ca9f795c7217b8fabaedb66364ae40c1",
    "python": "e43c953d8a2c81a2afd66fb81b5c785a32fcc283d0fb58b96ae6345fd45df77c",
}


def u16(value):
    return pack("<H", value)


def u32(value):
    return pack("<I", value)


def array(text, identifier):
    match = re.search(r"\b" + identifier + r"\[[^\n]*? = \{\n(.*?)\n\};", text, re.DOTALL)
    if not match:
        raise ValueError(f"missing array {identifier}")
    return match[1]


def enum(text, label):
    values = re.search(r"enum " + label + r" \{(.*?)\};", text, re.DOTALL)[1]
    return {key: int(value) for key, value in re.findall(r"(\w+) = (\d+)", values)}


def rows(table):
    for key, row in re.findall(r"^  \[(\w+)\] = \{(.*?)\},", table, re.MULTILINE | re.DOTALL):
        yield key, row


def strings(text, label, ids):
    pairs = re.findall(r'^\s*\[(\w+)\] = ("(?:[^"\\]|\\.)*"),$', array(text, label), re.MULTILINE)
    return {ids[key]: ast.literal_eval(raw.replace(r"\?", "?")).split("\0", 1)[0] for key, raw in pairs}


class Pack:
    def __init__(self):
        self.data = bytearray(64)
        self.header = [0] * 16
        self.cache = {}

    def add(self, item):
        if item not in self.cache:
            self.cache[item] = len(self.data)
            self.data.extend(item)
        return self.cache[item]

    def name(self, text):
        raw = text.encode("utf-8")
        return self.add(u16(len(raw)) + raw)

    def finish(self):
        self.header[0] = int.from_bytes(b"RVG1", "little")
        pack_into("<16I", self.data, 0, *self.header)
        return bytes(self.data)


# A lexer state is a priority list of intervals over Unicode scalars,
# including a separate end-of-input condition. The C scanner represents
# EOF and an actual NUL with the same lookahead but different eof flags.
MAX = 0x10FFFF
ALL = [(0, MAX)]


def merged(ranges):
    result = []
    for lo, hi in sorted(ranges):
        if lo > hi:
            continue
        if result and result[-1][1] >= lo - 1:
            result[-1] = result[-1][0], max(hi, result[-1][1])
        else:
            result.append((lo, hi))
    return result


def intersect(left, right):
    i = j = 0
    while i < len(left) and j < len(right):
        lo = max(left[i][0], right[j][0])
        hi = min(left[i][1], right[j][1])
        if lo <= hi:
            yield lo, hi
        if left[i][1] < right[j][1]:
            i += 1
        else:
            j += 1


def complement(items):
    start = 0
    for lo, hi in items:
        if lo > start:
            yield start, lo - 1
        start = hi + 1
    if start <= MAX:
        yield start, MAX


def point(value):
    if value.startswith("'"):
        return ord(ast.literal_eval(value.replace(r"\?", "?")))
    return int(value, 0)


CHAR = r"'(?:[^'\\]|\\.)+'"
NUMBER = r"(?:0x[0-9a-fA-F]+|\d+)"


def condition(node, sets):
    if isinstance(node, ast.Name):
        if node.id == "eof":
            return True, []
        spans = sets[node.id]
        return bool(spans and spans[0][0] == 0), spans
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.Not):
        eof, spans = condition(node.operand, sets)
        return not eof, list(complement(spans))
    if isinstance(node, ast.BoolOp):
        eof, spans = condition(node.values[0], sets)
        for item in node.values[1:]:
            end, more = condition(item, sets)
            if isinstance(node.op, ast.And):
                eof, spans = eof and end, list(intersect(spans, more))
            else:
                eof, spans = eof or end, merged(spans + more)
        return eof, spans
    if not isinstance(node, ast.Compare) or len(node.ops) != 1:
        raise ValueError(ast.dump(node))
    left, right = node.left, node.comparators[0]
    reverse = isinstance(right, ast.Name)
    if reverse:
        left, right = right, left
    if not isinstance(left, ast.Name) or left.id != "lookahead":
        raise ValueError(ast.dump(node))
    value = ast.literal_eval(right)
    op = type(node.ops[0])
    if reverse:
        op = {ast.Lt: ast.Gt, ast.LtE: ast.GtE}[op]
    spans = merged({
        ast.Eq: [(value, value)], ast.NotEq: [(0, value - 1), (value + 1, MAX)],
        ast.Lt: [(0, value - 1)], ast.LtE: [(0, value)],
        ast.Gt: [(value + 1, MAX)], ast.GtE: [(value, MAX)]
    }[op])
    return bool(spans and spans[0][0] == 0), spans


def lexer(text, symbols, data, function):
    match = re.search(r"static bool " + function + r"\(.*?switch \(state\) \{(.*?)\n  \}",
                      text, re.DOTALL)
    if not match:
        return 0
    sets = {}
    for name, values in re.findall(r"TSCharacterRange (\w+)\[\] = \{(.*?)\};", text, re.DOTALL):
        values = re.sub(CHAR, lambda m: str(point(m[0])), values)
        numbers = [int(x, 0) for x in re.findall(NUMBER, values)]
        sets[name] = merged(list(zip(numbers[::2], numbers[1::2], strict=True)))

    @lru_cache(None)
    def parse(rule):
        rule = re.sub(r"set_contains\((\w+), \d+, lookahead\)", r"\1", rule)
        rule = rule.replace("&&", " and ").replace("||", " or ")
        rule = re.sub(r"!(?!=)", " not ", rule)
        return condition(ast.parse("(" + rule + ")", mode="eval").body, sets)

    table = bytearray()
    for state, body in re.findall(r"case (\d+):(.*?)END_STATE\(\);", match[1], re.DOTALL):
        if int(state) * 8 != len(table):
            raise ValueError(f"non-contiguous lexer {function} at state {state}")
        accepted = eof_move = 0
        moves = []
        remaining = ALL

        def add(on_eof, spans, step):
            nonlocal remaining, eof_move
            if not 0 < step < 2048 or step == 1024:
                raise ValueError(f"transition too large: {step}")
            if on_eof and not eof_move:
                eof_move = step
            for lo, hi in intersect(remaining, spans):
                moves.append((lo, hi, step))
            remaining = list(intersect(remaining, list(complement(spans))))

        body = re.sub(CHAR, lambda m: str(point(m[0])), body)
        for line in body.split(";"):
            line = line.strip()
            if not line:
                continue
            if token := re.fullmatch(r"ACCEPT_TOKEN\((\w+)\)", line):
                accepted = symbols[token[1]] + 1
            elif group := re.fullmatch(r"ADVANCE_MAP\((.*)\)", line, re.DOTALL):
                numbers = [int(x.strip(), 0) for x in group[1].split(",") if x.strip()]
                for code, destination in zip(numbers[::2], numbers[1::2], strict=True):
                    add(code == 0, [(code, code)], destination + 1)
            elif rule := re.fullmatch(r"(?:if \((.*)\)\s+)?(ADVANCE|SKIP)\((\d+)\)", line, re.DOTALL):
                end, intervals = parse(rule[1]) if rule[1] else (True, ALL)
                add(end, intervals, int(rule[3]) + 1 + (1024 if rule[2] == "SKIP" else 0))
            else:
                raise ValueError(f"unexpected transition in {function}: {line}")

        # Each range ends at an inclusive scalar. The next state occupies
        # bits 21..30 (zero means stop). Bit 31 skips a token prefix.
        edges = []
        moves.extend((lo, hi, 0) for lo, hi in remaining)
        for _, hi, target in sorted(moves):
            if edges and edges[-1] >> 21 == target:
                edges.pop()
            edges.append((target << 21) | hi)
        if edges and edges[-1] >> 21 == 0:
            edges.pop()
        pointer = data.add(u16(len(edges)) + b"".join(u32(edge) for edge in edges))
        table.extend(pack("<HHI", accepted, eof_move, pointer))
    if not table:
        raise ValueError(f"empty lexer {function}")
    return data.add(bytes(table))


def symbol_tables(text, symbols, fields, data):
    names = strings(text, "ts_symbol_names", symbols)
    mapping = {symbols[key]: symbols[value] for key, value in re.findall(
        r"\[(\w+)\] = (\w+),", array(text, "ts_symbol_map"))}
    result = bytearray()
    for key, metadata in rows(array(text, "ts_symbol_metadata")):
        i = symbols[key]
        if len(result) != i * 8:
            raise ValueError(f"missing metadata before {key}")
        flags = int(".visible = true" in metadata) | 2 * int(".named = true" in metadata)
        result.extend(pack("<IHH", data.name(names[i]), mapping[i], flags))
    if len(result) != len(symbols) * 8:
        raise ValueError("incomplete metadata")
    data.header[1] = data.add(bytes(result))
    names = strings(text, "ts_field_names", fields)
    data.header[2] = data.add(u32(0) + b"".join(u32(data.name(names[i])) for i in range(1, len(fields) + 1)))


def productions(text, symbols, fields, count, data):
    entries = [(fields[f], int(i), bool(inherited)) for f, i, inherited in re.findall(
        r"\{(\w+), (\d+)(, .inherited = true)?\}", array(text, "ts_field_map_entries"))]
    slices = {}
    for key, row in rows(array(text, "ts_field_map_slices")):
        start, length = map(int, re.findall(r"\d+", row))
        slices[int(key)] = entries[start:start+length]
    aliases = {}
    if " ts_alias_sequences[" in text:
        for key, row in rows(array(text, "ts_alias_sequences")):
            aliases[int(key)] = {int(i): symbols[a] for i, a in re.findall(r"\[(\d+)\] = (\w+)", row)}
    table = bytearray()
    for production in range(count):
        # The cursor reports a field on the nearest non-inherited edge.
        # An inherited entry points to a field described by the child.
        names = {}
        for field, child, inherited in slices.get(production, ()):
            if not inherited:
                names.setdefault(child, field)
        overrides = aliases.get(production, {})
        children = sorted(names.keys() | overrides.keys())
        result = bytearray(u16(len(children)))
        for i in children:
            result.extend(pack("<HHH", i, names.get(i, 0), overrides.get(i, 0)))
        table.extend(u32(data.add(bytes(result))))
    data.header[5] = data.add(bytes(table))


def actions(text, symbols, data):
    ids = {}
    table = bytearray()
    kinds = {"SHIFT": 1, "SHIFT_EXTRA": 2, "SHIFT_REPEAT": 3,
             "REDUCE": 4, "ACCEPT_INPUT": 5, "RECOVER": 6}
    for line in array(text, "ts_parse_actions").splitlines():
        key, count = map(int, re.match(r"\s*\[(\d+)\] = \{.entry = \{.count = (\d+),", line).groups())
        choices = re.findall(r"([A-Z_]+)\(([^)]*)\)", line)
        if len(choices) != count:
            raise ValueError(f"incomplete action {key}")
        result = bytearray(u16(count))
        for name, args in choices:
            parts = args.split(", ")
            size = precedence = production = 0
            if name == "REDUCE":
                target = symbols[parts[0]]
                size, precedence, production = map(int, parts[1:])
            else:
                target = int(args) if args else 0
            result.extend(pack("<BBHHh", kinds[name], size, target, production, precedence))
        ids[key] = len(ids)
        table.extend(u32(data.add(bytes(result))))
    data.header[4] = data.add(bytes(table))
    return ids


def rows_lr(text, symbols, ids, config, data):
    modes = {}
    for key, row in rows(array(text, "ts_lex_modes")):
        values = dict(re.findall(r"\.(\w+) = (-?\d+)", row))
        if row == "(TSStateId)(-1),":
            values["lex_state"] = -1
        if int(values.get("reserved_word_set_id", 0)):
            raise ValueError("unsupported reserved keyword set")
        modes[int(key)] = int(values["lex_state"]) & 65535, int(values.get("external_lex_state", 0))

    def cell(symbol, kind, value):
        index = symbols[symbol]
        token = index < config["TOKEN_COUNT"]
        if token != (kind == "ACTIONS"):
            raise ValueError(f"inconsistent action for {symbol}")
        return index, ids[int(value)] if token else int(value)

    result = bytearray()

    def append(state, entries):
        if state != len(result) // 8:
            raise ValueError(f"non-contiguous parse table at {state}")
        pairs = sorted(entries)
        row = u16(len(pairs)) + b"".join(pack("<HH", k, v) for k, v in pairs)
        result.extend(pack("<IHH", data.add(row), *modes[state]))

    dense = re.sub(r"\[STATE\((\d+)\)\]", r"[\1]", array(text, "ts_parse_table"))
    for key, values in rows(dense):
        cells = re.findall(r"\[(\w+)\] = (ACTIONS|STATE)\((\d+)\)", values)
        append(int(key), [cell(*item) for item in cells])
    small = array(text, "ts_small_parse_table")
    indices = {int(offset): int(key) for key, offset in re.findall(
        r"\[SMALL_STATE\((\d+)\)\] = (\d+)", array(text, "ts_small_parse_table_map"))}
    for offset, length, values in re.findall(
            r"^  \[(\d+)\] = (\d+),(.*?)(?=^  \[|\Z)", small, re.MULTILINE | re.DOTALL):
        entries = []
        groups = re.findall(r"(ACTIONS|STATE)\((\d+)\), (\d+),\s+([\w,\s]+?)(?=ACTIONS\(|STATE\(|\Z)", values)
        if len(groups) != int(length):
            raise ValueError(f"missing cell at {offset}")
        for kind, value, count, keys in groups:
            names = re.findall(r"\w+", keys)
            if len(names) != int(count):
                raise ValueError(f"missing keys at {offset}")
            entries.extend(cell(name, kind, value) for name in names)
        append(indices[int(offset)], entries)
    if len(result) != 8 * config["STATE_COUNT"]:
        raise ValueError("incomplete parse table")
    data.header[3] = data.add(bytes(result))


def external(text, symbols, data):
    ids = enum(text, "ts_external_scanner_symbol_identifiers")
    mapping = {ids[key]: symbols[value] for key, value in re.findall(
        r"\[(\w+)\] = (\w+),", array(text, "ts_external_scanner_symbol_map"))}
    data.header[12] = data.add(b"".join(u16(mapping[i]) for i in range(len(ids))))
    modes = {0: 0}
    for key, row in rows(array(text, "ts_external_scanner_states")):
        modes[int(key)] = sum(1 << ids[x] for x in re.findall(r"\[(\w+)\] = true", row))
    data.header[13] = data.add(b"".join(u32(modes[i]) for i in range(len(modes))))


def generate(text):
    config = {k: int(v) for k, v in re.findall(r"^#define (\w+) (\d+)$", text, re.MULTILINE)}
    if config["LANGUAGE_VERSION"] not in (14, 15):
        raise ValueError("unsupported grammar version")
    symbols = {"ts_builtin_sym_end": 0, **enum(text, "ts_symbol_identifiers")}
    fields = enum(text, "ts_field_identifiers")
    if len(symbols) != config["SYMBOL_COUNT"] + config["ALIAS_COUNT"]:
        raise ValueError("symbol count mismatch")
    data = Pack()
    symbol_tables(text, symbols, fields, data)
    productions(text, symbols, fields, config["PRODUCTION_ID_COUNT"], data)
    ids = actions(text, symbols, data)
    rows_lr(text, symbols, ids, config, data)
    data.header[6] = lexer(text, symbols, data, "ts_lex")
    data.header[7] = lexer(text, symbols, data, "ts_lex_keywords")
    if data.header[7]:
        data.header[8] = symbols[re.search(r"\.keyword_capture_token = (\w+),", text)[1]]
    data.header[9:12] = config["TOKEN_COUNT"], len(symbols), config["EXTERNAL_TOKEN_COUNT"]
    if data.header[11]:
        external(text, symbols, data)
    data.header[14:16] = config["STATE_COUNT"], len(fields)
    return data.finish()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("language", choices=SOURCES)
    parser.add_argument("archive", type=Path, help="local copy of the pinned .crate")
    parser.add_argument("--output", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    version, sha256, path = SOURCES[args.language]
    if hashlib.sha256(args.archive.read_bytes()).hexdigest() != sha256:
        raise SystemExit(f"expected {version}, SHA-256 {sha256}")
    with tarfile.open(args.archive) as archive:
        source = archive.extractfile(version + "/" + path).read().decode("utf-8")
    result = generate(source)
    output = args.output or ROOT / f"core/syntax/syntax_{args.language}.bin"
    if hashlib.sha256(result).hexdigest() != TABLES[args.language]:
        raise SystemExit(f"unexpected table digest for {version}")
    if args.check:
        if result != output.read_bytes():
            raise SystemExit(f"{output.name} differs from {version}")
    else:
        output.write_bytes(result)
    print(f"{version} {len(result):,} bytes, SHA-256 {hashlib.sha256(result).hexdigest()}")


if __name__ == "__main__":
    main()
