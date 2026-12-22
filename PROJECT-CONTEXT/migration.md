# Moving the standard library and compiler to RustV

The development goal is to replace the standard library's external implementations one dependency at a time and run the compiler in RustV. Keep an independent Rust bootstrap. Preserve the 0.0.9 API, including argument names, errors and target behavior, while each replacement lands.

## Measure the remaining work

After `make build/vendor.toml`, run `python3 tools/stdlib_progress.py`. Use `--json` for each direct dependency's owners and all resolved external versions. The inventory includes optional features and platform dependencies in `stdlib/Cargo.toml` and workspace members. It excludes the compiler tools, separate browser manifests and SDK extension crates outside this workspace. Count the mirror separately with `python3 tools/vendor_sdk.py --prepare`. The initial inventory at `4552597f` had 96 distinct direct external names and 542 external versions in the full graph. A removed direct dependency may remain in a transitive graph. Check every lockfile before removing an archive and follow the [mirror guide](../stdlib/vendor/README.md).

The same tool counts public functions in `use std` modules, excluding
record constructors, prelude built-ins, engine bindings and SDK packages.
`tools/docs_api.py` records each declaration it actually exports from
RustV. The JSON `functions` object lists `rustv` and `other` names by
module. A RustV body can use host operations, and Rust entry points can
delegate internal work to RustV. These counts describe where public
functions are defined. Measure remaining dependencies separately. The
baseline at `4552597f` had 545 RustV function bodies among 1,751 functions
in 70 modules. Check catalog coverage with `python3 tests/stdlib_sources.py`.

For the compiler run `make build/rustv2 && python3 tools/bootstrap_report.py`. The report checks generated code across stages. Compiler logic in `bootstrap/*.rs` still runs in later stages, so identical output alone does not establish self-hosting. Keep the seed independent of generated code. Place replacements in `compiler/*.rv`, invoke them under `cfg(rv_scanner)` and check failure diagnostics and successful output against the seed. The shared runtime path validator in `compiler/embedded.rv` has a seed in `bootstrap/synchronous.rs` and coverage in `tests/shared_sync.py`.

The compiler checks target support in `compiler/targets.rv` with a Rust seed in `bootstrap/capabilities.rs`. The host reads installed pack metadata and builds diagnostic text. `python3 tests/capabilities.py` compares all three stages without an SDK.

## Standard library ports

- `core/encoding.rv` implements hexadecimal text, integer formatting and strict padded Base64. Preserve invalid symbol offsets, padding priority and the final unused bits check. The native SDK, compiled WebAssembly and playground use that source. The standalone harness in `tests/encoding_core.py` uses a host oracle and a public RustV client. BSON still uses both crates transitively. The `hex` package remains a precompiled SDK binding.
- `core/url.rv` parses and formats numeric IPv4 and IPv6 addresses, including IPv4-mapped addresses. `stdlib/modules/ip.rs` exports the generated type and parser. Keep `url.Ip` a read-only result in the signature tables. Compare with the host parser using `python3 tests/synchronous_ip.py`. General URL handling still depends on `url`.
- `core/table_summary.rv` replaces `streaming-stats` in native table summaries. The Rust host retains file and worker handles. Keep the floating-point operation order for row updates and batch merges. The two SDK builders generate a synchronous module. The first removal of an entire vendored archive reduced the mirror to 603 versions and the standard library to 93 direct names and 541 external versions. Test old checkout upgrades and clean offline builds with `python3 tests/vendor_sources.py`.
- `core/csv_index.rv` implements the csv-index disk format and checked lookups for file and memory cursors. It gets record offsets from the existing CSV parser. The native SDK embeds one shared synchronous runtime in `crate::native_core::rustv` with `--export-runtime` on the table summaries. New native-only modules use `--use-runtime` in both builders and the stage comparison in `make check-bootstrap`.
- `core/random_stream.rv` implements the HC-128 tables and bounded sampling for `random.hc128`. Preserve the little-endian seed in `core/binary.rv`, the two-word order and the exact draw rejection rule. `stdlib/modules/random_stream.rs` supplies entropy and one locked cursor per stream. Run `python3 tests/data.py` for 0.0.9 reference vectors and table boundaries in `tests/random_stream.rv`. The `rand_hc` archive is retired. `byteorder` remains pinned by `stdlib/vendor/graphics.lock` outside the native graph.
- `core/task.rv` defines the one-worker fallback for `task.cpu_count` and bounds the worker count for column summaries. The process affinity and quota come from the Rust host's `std::thread::available_parallelism` primitive. The removed `threadpool` crate was the last consumer of `num_cpus` and `hermit-abi`. Exercise missing counts, oversized requests and the real OS result with `tests/task_pool.rs` in `make check-bootstrap`.
- `core/stats_table.rv` schedules `stats.describe` batches and checks outcomes in selection order via `task.map_limit`. The host consumes a private snapshot on the existing blocking executor, leaving the live table reusable. A shared permit held inside the blocking closure limits work across concurrent calls even on cancellation. A bounded batch keeps medians from queuing work for 65,536 columns at once. `tests/csv_stream.rv` covers concurrent snapshots at the 1,024-row threshold and a partial final batch. The SDK no longer imports `crossbeam-channel` directly. It remains in the file watcher graph.
- `core/ids.rv` generates NanoIDs with bytes from `random.bytes`. Discard the incomplete final cycle before taking a remainder. Preserve length checks before alphabet checks and reject non-ASCII input before duplicates. Compile `core/ids.rv tests/nanoid.rv` together to test every alphabet size with a deterministic callback. `tests/identifiers.rv` checks the installed API including the maximum output length.
- For generated standard modules keep non-API helpers prefixed with `_` and re-export the public functions explicitly from the enclosing Rust module. The API extractor in `tools/docs_api.py` skips these helpers. Verify the complete signature tables with `python3 tools/standard_signatures.py`. Update the generation lists in both `Makefile` and `tools/build_portable_sdk.py`.

## Compiler ports

- `compiler/places.rv` and `compiler/reads.rv` decide when to borrow fields, comparisons, list entries, buffers, JSON, joins and text loops. Later stages use `bootstrap/reads.rs` to provide binding and type facts. Keep comparison token access lazy since both sides can span the rest of a file. The seed implements the same rules in Rust. Check snapshots and the 64-piece join boundary with `python3 tests/borrowed_reads.py` and run `python3 tests/comparisons.py` for expression boundaries.
- `compiler/names.rv` selects reserved names for aliases, patterns, renames and console bindings. `compiler/fields.rv` locates expression and format boundaries in interpolations. The Rust seed lives in `bootstrap/parser.rs` and `bootstrap/interpolation.rs`. Check the parser and editor with `python3 tests/interpolation.py`, `python3 tests/aliases.py` and `python3 tests/lsp.py`.
