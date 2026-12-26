# SPDX-License-Identifier: GPL-3.0-only
"""Native and compiled WebAssembly output must agree, including evaluation order."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

import target_parity

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = {
    "runtime/target_parity": target_parity.transcript(),
    "runtime/target_pipeline": target_parity.PIPELINE,
    "language/portable_language": "milk 00->04, tea 02->05\n",
    "language/default_arguments": "read 3\nread 1\nread 2\nread 6\n123 456 5\n",
    "types/methods": "receiver\n3\n1\n2\nok! 123\n",
    "types/traits": "tea 7\ntea 7\ntea/-\n",
    "types/associated": "health\nname\nKal Sam 7 Kal\n",
    "types/supertraits": "inherited traits ok\n",
    "types/trait_defaults": "£6 £pass 10\n",
    "types/user_iteration": "once\niteration ok\n",
    "types/generic_bodies": "generic bodies ok\n",
    "math/numeric_bounds": "numeric bounds ok\n",
    "math/integer_math": "integer math ok\n",
    "math/integer_text": "integer text ok\n",
    "math/conditional_updates": "conditional counters ok\n",
    "collections/algorithms": "algorithms ok\n",
    "collections/hash_tables": "hash tables ok\n",
    "collections/hash_keys": "hash keys ok\n",
    "types/ordered_types": "ordered records and variants ok\n",
    "collections/rings": "9 2 3\n",
    "collections/ordered_library": "library keys ok\n",
    "types/inferred_bindings": "🌱\n2..4\n",
    "types/inference_holes": "inferred types ok\n",
    "language/defer": "return\nflush\nclose\nfail\nclose\noption\noption\ntry\niteration 0\nmiddle\niteration 1\niteration 2\nvalue\nloop\nf 0\nf 7\nunit\ndone\nnew\ninside\noriginal\n",
    "language/control_paths": "21 22 4 16\n",
    "types/recursive_values": "20 end\n",
    "types/boxed_values": "28 hello!\n",
    "types/boxed_json": '{"value":1,"next":{"value":2,"next":null}}\n',
    "types/closure_types": "fern a fern\n",
    "language/function_values": "42 start increment 7\n",
    "language/nested_callbacks": "nested callbacks\n",
    "runtime/library_functions": "library functions ok\n",
    "language/mutable_functions": "mutable callbacks ok\n",
    "language/pattern_coverage": "3 4\n4 10 11\n",
    "formats/json_numbers": "JSON numbers passed\n",
    "formats/json_stream": "$.items[1].quantity: expected int, found text at line 1 column 68\n茶🍵 123 4\n",
    "language/format_fields": "read 0\nread 1\n+12.5% ···12.5%\n",
    "math/numeric": "numeric ok\n",
    "math/matrix": "det -4 fit 0.90 0.90\n",
    "math/stats_numeric": "line 9 -2 sample 2\n",
    "math/stats_windows": "windows 4 median 3 range 7\n",
    "text/utf16": "unicode boundaries ok\n",
    "network/url_segments": "URL segments ok\n",
    "text/text_storage": "text storage ok\n",
    "text/unicode": "é 5 9\n",
    "formats/byte_comparison": "byte comparison ok\n",
    "formats/csv_bytes": "CSV bytes ok\n",
    "formats/csv_typed": 'CSV record 3 field "count": expected an integer\ntyped CSV ok\n',
    "storage/schema_migration": '{"humidity_pct":0,"site":"field"}\nmigration ok\n',
    "language/borrowed_reads": "11\n",
    "text/text_bytes": "UTF-8 bytes ok\n",
    "types/associated_types": "7 hi 4 65 x12\n",
    "types/generic_traits": "#2 #3 #4 2 9\n",
    "types/where_clauses": "12! 6\n",
    "language/const_lengths": "0 3 8 16 5\n",
    "language/arrays": "once\n22 255 xy\n",
    "language/widths": "255 -8 1014 0xff\n",
    "language/folding": "left\nright\ncall\n71 22 0\n",
    "language/invocations": "input\n255\n",
    "runtime/instructions": "14 second! 5\n",
    "language/bit_updates": "bit updates ok\n",
    "formats/binary_layouts": "binary layouts ok\n",
    "formats/binary_packets": "binary ok\n",
    "language/value_transfers": "transfers ok\n",
    "language/write_inputs": "write inputs ok\n",
    "runtime/structured_errors": "explain\n[quantity] missing at items.csv:4:7\n",
    "runtime/validation": ("value 2\nvalue 5\nerror 9\nwork 5\nrelease 5\nwork 0\nrelease 0\n"
                   "work 5\nbroken 5\nwork 0\nbroken 0\nvalidation ok\n"),
    "runtime/standard_labels": "read 5\nread 1\nstop\nrelease 9\nread 7\nread 6\nstandard labels ok\n",
    "runtime/standard_calls": "library arguments ok\n",
    "collections/buffer_reads": "buffer reads agree\n",
    "collections/indexed_reads": "indexed reads agree\n",
    "collections/local_lists": "local lists ok\n",
    "collections/ordered_collections": "stack and multimap ok\n",
    "math/graph": "graph ok\n",
    "math/graph_analysis": "graph analysis ok\n",
    "math/intervals": "ranges ok\n",
    "collections/iter_pipelines": "begin\npull 1\npull 2\npull 3\npull 1\npull 2\npull 1\npull 2\npull 3\nend\npull 9\npipelines ok\n",
    "collections/iter": "start\npull 1\npull 2\npull 3\nstop\nlazy iterators ok\n",
}


SENSOR = ROOT / "examples/sensor_peaks.rv"
PEAKS = "freezer -14 above limit\nhumidity 45 within limit\n"


def playground():
    # Use the exact transcripts from the native and compiled WebAssembly runs.
    names = ("language/arrays", "language/const_lengths", "types/methods", "language/default_arguments", "language/function_values", "language/nested_callbacks",
             "language/widths", "language/bit_updates", "math/integer_math", "math/numeric_bounds", "formats/csv_bytes", "formats/json_numbers",
             "network/url_segments", "language/format_fields", "formats/byte_comparison")
    programs = {str(ROOT / f"tests/programs/{name}.rv"): FIXTURES[name] for name in names}
    programs[str(SENSOR)] = PEAKS
    subprocess.run(["node", ROOT / "tests/browser/modern_playground.cjs"], check=True, timeout=120,
                   input=json.dumps(programs).encode())


def compare(backend, run):
    programs = {ROOT / f"tests/programs/{name}.rv": output for name, output in FIXTURES.items()}
    programs[SENSOR] = PEAKS
    for source, expected in programs.items():
        actual = run(source)
        wanted = expected.encode("utf-8")
        if actual != wanted:
            pos = next((i for i, (a, b) in enumerate(zip(actual, wanted)) if a != b), min(len(actual), len(wanted)))
            raise AssertionError((backend, source, pos, actual[pos:pos + 120], wanted[pos:pos + 120]))
    print(f"{backend} matched all {len(programs)} language and library fixtures", flush=True)


def compiled_web(driver, work, env=None):
    report = work / "inventory report.wasm"
    run = '''const {compiledProgram} = require(process.argv[1]);
const result = compiledProgram(require("fs").readFileSync(0))({args: []});
require("assert").strictEqual(result.status, 0, process.argv[2] + " " + (result.error || result.stderr));
require("assert").strictEqual(result.frame, undefined);
process.stdout.write(result.stdout);'''

    def compile_console(source):
        subprocess.run([driver, "web", "--console", source, "-o", report],
                       cwd=work, env=env, check=True, timeout=200)
        return subprocess.check_output(["node", "-e", run, ROOT / "web/worker.js", source.name],
                                       input=report.read_bytes(), timeout=60)

    compare("compiled WebAssembly", compile_console)
    subprocess.run([driver, "web", "--console", target_parity.FAILURE, "-o", report],
                   cwd=work, env=env, check=True, timeout=200)
    failure = """const {compiledProgram} = require(process.argv[1]);
const {status, stdout, stderr} = compiledProgram(require("fs").readFileSync(0))({args: []});
process.stdout.write(JSON.stringify([status, stdout, stderr]));"""
    actual = json.loads(subprocess.check_output(["node", "-e", failure, ROOT / "web/worker.js"],
                                                input=report.read_bytes(), timeout=60))
    assert actual == [1, target_parity.CLEANUP.decode(), target_parity.MESSAGE.decode()], actual
    # A table needs the native worker pool. Report this at the RustV source
    # even through an alias, before invoking the web code generator.
    for name, body in [("table", "fn main() { m.table([0], false, false, false); }"),
                       ("Table", "fn sample(m.Table t) {} fn main() {}")]:
        source = work / "table.rv"
        source.write_text("use std stats as m;\n" + body, encoding="utf-8")
        result = subprocess.run([driver, "web", "--console", source, "-o", report],
                                cwd=work, env=env, capture_output=True, text=True, timeout=60)
        assert result.returncode != 0 and f"stats.{name} requires the native table runtime" in result.stderr, result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    target = parser.add_mutually_exclusive_group()
    target.add_argument("--web", action="store_true", help="run the compiled WebAssembly target")
    target.add_argument("--playground", action="store_true", help="run interpreter and resource checks")
    parser.add_argument("drivers", type=Path, nargs="*", default=[ROOT / "build/rustv1"])
    args = parser.parse_args()
    if args.playground:
        playground()
        raise SystemExit
    for path in args.drivers:
        driver = path.resolve()
        with tempfile.TemporaryDirectory(prefix="RustV language ") as work:
            if args.web:
                compiled_web(driver, Path(work))
            else:
                target_parity.native_error(driver, Path(work))
                compare(driver.name, lambda src: subprocess.check_output(
                    [driver, "run", src], cwd=work, timeout=180))
