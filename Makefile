COMPILER_SOURCES := bootstrap/compiler.rs bootstrap/diagnostics.rs bootstrap/source_diagnostics.rs bootstrap/json.rs bootstrap/assets.rs bootstrap/launch.rs bootstrap/game_host.rs bootstrap/work.rs bootstrap/web.rs web/entry.rs docs/tutorials/glow.rv bootstrap/synchronous.rs bootstrap/abi.rs bootstrap/abi_runtime.rs bootstrap/abi_bytes.rs bootstrap/abi_arrays.rs bootstrap/abi_memory.rs bootstrap/abi_slices.rs bootstrap/scalar.rs bootstrap/pure.rs bootstrap/exit_status.rs native/engine.rs native/canvas.rs core/lantern_math.rv stdlib/modules/math.rs stdlib/modules/text.rs stdlib/modules/text_segments.rs stdlib/modules/text_storage.rs bootstrap/parser.rs bootstrap/reads.rs bootstrap/signatures.rs bootstrap/tables.rs bootstrap/mutations.rs bootstrap/runtime.rs bootstrap/value_types.rs bootstrap/collections.rs bootstrap/maps.rs bootstrap/map_serde.rs bootstrap/slices.rs bootstrap/sorting.rs bootstrap/seed_executor.rs VERSION
COMPILER_SOURCES += bootstrap/capabilities.rs bootstrap/capabilities.api
COMPILER_SOURCES += bootstrap/console.rs tools/console.rv compiler/names.rv compiler/fields.rv
COMPILER_SOURCES += bootstrap/bundle.rs tools/application_image.rv tools/application_dependencies.rv tools/application_archive.rv core/zip_layout.rv LICENSE core/LICENSE.color.txt core/LICENSE.syntax.txt core/LICENSE.unicode.txt core/LICENSE.zones.txt
COMPILER_SOURCES += bootstrap/api.rs tools/api_diff.rv compiler/scanner.rv compiler/integers.rv compiler/parameters.rv
COMPILER_SOURCES += bootstrap/declarations.rs bootstrap/constructor_checks.rs bootstrap/flow.rs bootstrap/calls.rs bootstrap/literals.rs bootstrap/interpolation.rs bootstrap/patterns.rs bootstrap/pattern_types.rs bootstrap/list_patterns.rs bootstrap/pattern_matrix.rs bootstrap/coverage.rs bootstrap/inference.rs bootstrap/semantic_types.rs bootstrap/shape_adapter.rs bootstrap/collection_literals.rs bootstrap/sets.rs core/seq.rv stdlib/modules/seq_types.rs
COMPILER_SOURCES += core/lantern_collision.rv core/lantern_rect.rv core/lantern_grid.rv core/lantern_mesh.rv core/lantern_movement.rv core/tween.rv
COMPILER_SOURCES += core/lantern_camera.rv
COMPILER_SOURCES += bootstrap/playground_export.rs bootstrap/workspace.rs $(wildcard bootstrap/workspace/*.rs) bootstrap/frontend.rs bootstrap/type_report.rs bootstrap/incremental.rs bootstrap/lockfile.rs bootstrap/format.rs
COMPILER_SOURCES += bootstrap/testing.rs bootstrap/test_time.rs bootstrap/benchmark.rs bootstrap/test_assertions.rs bootstrap/source_sites.rs bootstrap/test_coverage.rs bootstrap/test_hits.rs bootstrap/named_arguments.rs
COMPILER_SOURCES += bootstrap/sdk.rs bootstrap/update.rs install.sh install.ps1
COMPILER_SOURCES += bootstrap/watch.rs bootstrap/play.rs bootstrap/preview_tests.rs web/preview.html $(wildcard bootstrap/starter_tests/*.rv)
COMPILER_SOURCES += bootstrap/modules.rs bootstrap/symbols.rs bootstrap/methods.rs bootstrap/implementations.rs bootstrap/function_values.rs bootstrap/constraints.rs bootstrap/supertraits.rs bootstrap/obligations.rs
COMPILER_SOURCES += bootstrap/type_aliases.rs bootstrap/layout.rs bootstrap/standard_types.rs bootstrap/type_requirements.rs bootstrap/catalog_index.rs bootstrap/standard.api bootstrap/records.api bootstrap/library_types.api
COMPILER_SOURCES += bootstrap/syntax_seed.rs
COMPILER_SOURCES += bootstrap/dependencies.rs bootstrap/ir.rs bootstrap/expression_ir.rs bootstrap/locals.rs bootstrap/integers.rs bootstrap/clauses.rs bootstrap/cleanup.rs bootstrap/closure_types.rs bootstrap/generics.rs bootstrap/trait_types.rs bootstrap/associated_types.rs bootstrap/recovery.rs
COMPILER_SOURCES += $(wildcard bootstrap/lsp/*.rs) bootstrap/lsp/catalog.api bootstrap/lsp/reference.css bootstrap/lsp/reference.js
COMPILER_SOURCES += core/lantern_clock.rv core/lantern_rhythm.rv
COMPILER_SOURCES += core/lantern_scene.rv core/lantern_motion.rv core/lantern_animation.rv
COMPILER_SOURCES += core/lantern_burst.rv core/lantern_sparks.rv
COMPILER_SOURCES += core/lantern_terrain.rv core/editing.rv stdlib/modules/editing_types.rs
COMPILER_SOURCES += core/unicode.rv
COMPILER_SOURCES += core/graph.rv stdlib/modules/graph_types.rs
COMPILER_SOURCES += core/tracing.rv core/json_string.rv stdlib/modules/tracing_types.rs
COMPILER_SOURCES += core/algorithms.rv core/parallel.rv core/streams.rv
COMPILER_SOURCES += core/binary.rv stdlib/modules/binary_types.rs
COMPILER_SOURCES += core/ranges.rv stdlib/modules/ranges_types.rs
COMPILER_SOURCES += core/iter.rv stdlib/modules/iter_types.rs
COMPILER_SOURCES += core/matrix.rv stdlib/modules/matrix_types.rs
COMPILER_SOURCES += core/initrd.rv core/cpio.rv stdlib/modules/initrd_types.rs
COMPILER_SOURCES += core/physics.rv core/physics_contacts.rv core/physics_solver.rv stdlib/modules/physics_types.rs
COMPILER_SOURCES += core/autodiff.rv core/autodiff_ops.rv core/autodiff_recurrent.rv stdlib/modules/autodiff_types.rs
COMPILER_SOURCES += core/safetensors.rv stdlib/modules/safetensors_types.rs
COMPILER_SOURCES += core/multipart.rv stdlib/modules/multipart_types.rs
COMPILER_SOURCES += core/sse.rv stdlib/modules/sse_types.rs
COMPILER_SOURCES += core/parquet.rv core/packed.rv stdlib/modules/packed_types.rs
COMPILER_SOURCES += core/sensors.rv core/sensors_trace.rv stdlib/modules/sensors_types.rs
COMPILER_SOURCES += core/datagrid.rv stdlib/modules/datagrid_types.rs
COMPILER_SOURCES += core/tokenizer.rv stdlib/modules/tokenizer_types.rs
COMPILER_SOURCES += core/transformer.rv stdlib/modules/transformer_types.rs
COMPILER_SOURCES += core/http_stream.rv core/calendar.rv core/utc.rv core/http_date.rv core/http_content.rv core/http_response.rv core/http_tus.rv stdlib/modules/http_stream_types.rs
COMPILER_SOURCES += core/dsp.rv stdlib/modules/dsp_types.rs
COMPILER_SOURCES += core/plot.rv stdlib/modules/plot_types.rs
COMPILER_SOURCES += core/strokes.rv stdlib/modules/strokes_types.rs core/syntax_tree.rv
COMPILER_SOURCES += core/sketch.rv stdlib/modules/sketch_types.rs
COMPILER_SOURCES += core/diff.rv stdlib/modules/diff_types.rs
COMPILER_SOURCES += core/humanize.rv
COMPILER_SOURCES += core/fuzzy.rv stdlib/modules/fuzzy_types.rs
COMPILER_SOURCES += core/semver.rv stdlib/modules/semver_types.rs
COMPILER_SOURCES += core/cbor.rv stdlib/modules/cbor_types.rs
COMPILER_SOURCES += core/crc.rv stdlib/modules/crc_types.rs
COMPILER_SOURCES += core/bigdecimal.rv stdlib/modules/bigdecimal_types.rs
COMPILER_SOURCES += core/packet.rv stdlib/modules/packet_types.rs
COMPILER_SOURCES += core/devicetree.rv stdlib/modules/devicetree_types.rs
COMPILER_SOURCES += core/multiboot.rv stdlib/modules/multiboot_types.rs
COMPILER_SOURCES += core/tar.rv stdlib/modules/tar_types.rs
COMPILER_SOURCES += core/vision.rv stdlib/modules/vision_types.rs
COMPILER_SOURCES += core/atlas.rv stdlib/modules/atlas_types.rs
COMPILER_SOURCES += core/fat.rv core/fat_tables.rv stdlib/modules/fat_types.rs
COMPILER_SOURCES += core/disk.rv core/disk_tables.rv stdlib/modules/disk_types.rs
COMPILER_SOURCES += core/buffer.rv stdlib/modules/buffer_types.rs
COMPILER_SOURCES += core/elf.rv stdlib/modules/elf_types.rs
COMPILER_SOURCES += core/pe.rv stdlib/modules/pe_types.rs
COMPILER_SOURCES += core/uefi.rv core/uefi_serial.rv core/uefi_ata.rv core/uefi_io.rv core/uefi_timer.rv core/uefi_events.rv core/uefi_fault.rv core/uefi_link.rv stdlib/modules/uefi_types.rs
COMPILER_SOURCES += core/arduino.rv core/arduino_records.rv core/arduino_blocks.rv core/arduino_control.rv core/arduino_avr.rv stdlib/modules/arduino_types.rs
COMPILER_SOURCES += core/firmware.rv stdlib/modules/firmware_types.rs
COMPILER_SOURCES += core/source.rv stdlib/modules/source_types.rs
COMPILER_SOURCES += core/modbus.rv stdlib/modules/modbus_types.rs
COMPILER_SOURCES += core/mqtt.rv stdlib/modules/mqtt_types.rs
COMPILER_SOURCES += core/wire.rv stdlib/modules/wire_types.rs
COMPILER_SOURCES += core/devices.rv stdlib/modules/devices_types.rs
COMPILER_SOURCES += core/encoding.rv core/encoding_sync.rv
COMPILER_SOURCES += core/html.rv stdlib/modules/html_types.rs
COMPILER_SOURCES += core/webapp.rv stdlib/modules/webapp_types.rs
COMPILER_SOURCES += core/ui.rv core/ui_view.rv core/ui_overlay.rv stdlib/modules/ui_types.rs
COMPILER_SOURCES += core/layout.rv stdlib/modules/layout_types.rs
COMPILER_SOURCES += core/forms.rv stdlib/modules/forms_types.rs
COMPILER_SOURCES += core/navigation.rv stdlib/modules/navigation_types.rs
COMPILER_SOURCES += core/neural.rv stdlib/modules/neural_types.rs
COMPILER_SOURCES += core/tensor.rv core/tensor_quantized.rv core/tensor_spatial.rv stdlib/modules/tensor_types.rs
COMPILER_SOURCES += core/numeric.rv stdlib/modules/numeric_types.rs
COMPILER_SOURCES += core/stats.rv core/stats_series.rv stdlib/modules/stats_types.rs
COMPILER_SOURCES += core/grid.rv stdlib/modules/grid_types.rs
COMPILER_SOURCES += core/collections.rv stdlib/modules/collections_types.rs
COMPILER_SOURCES += core/history.rv stdlib/modules/history_types.rs
COMPILER_SOURCES += core/music.rv core/notes.rv stdlib/modules/music_types.rs
COMPILER_SOURCES += core/geo.rv core/pcm.rv stdlib/modules/geo_types.rs stdlib/modules/pcm_types.rs
COMPILER_SOURCES += core/resample.rv stdlib/modules/resample_types.rs
COMPILER_SOURCES += core/random.rv core/random_draw.rv core/seeded.rv
COMPILER_SOURCES += core/math.rv core/math_text.rv core/url.rv core/url_address.rv
COMPILER_SOURCES += $(wildcard core/native_*.rv)
COMPILER_SOURCES += core/text.rv core/text_case.rv core/text_views.rv core/decimal.rv core/decimal_shortest.rv core/text_decimal.rv core/unicode_case.bin core/LICENSE.unicode.txt stdlib/modules/text_types.rs
BYTE_SOURCES := core/bytes.rv core/byte_search.rv core/byte_runs.rv core/byte_segments.rv core/utf8_decode.rv
COMPILER_SOURCES += $(BYTE_SOURCES) stdlib/modules/bytes.rs stdlib/modules/byte_storage.rs stdlib/modules/byte_segments.rs
COMPILER_SOURCES += bootstrap/spelling.rs bootstrap/constants.rs bootstrap/constant_bridge.rs bootstrap/lengths.rs bootstrap/record_rules.rs
COMPILER_SOURCES += bootstrap/operations.rs stdlib/modules/error_host.rs core/error_context.rv core/error.rv core/option.rv core/result.rv
COMPILER_SOURCES += bootstrap/starters.rs bootstrap/exercises.rs $(wildcard examples/lantern/*.rv examples/lantern/*.json)
COMPILER_SOURCES += $(wildcard docs/tutorials/*.rv docs/tutorials/*.json docs/tutorials/ferry/* docs/tutorials/post/*)
COMPONENTS := $(sort $(wildcard compiler/*.rv))
STAGE1 := build/scanner.rs
STAGE2 := build/scanner-stage2.rs
LIBRARIES := librustv_std.rlib librustv_modules.rlib librustv_audio.rlib librustv_parquet.rlib
SDK_LIBS := $(LIBRARIES) librustv_lantern.rlib librustv_visual_check.rmeta librustv_visual_check.rlib
SDK_GUIDES := core/LICENSE.color.txt core/LICENSE.syntax.txt core/LICENSE.unicode.txt core/LICENSE.zones.txt stdlib/sdl.lock $(wildcard stdlib/sdl/LICENSE*.txt) $(sort $(wildcard docs/*.md docs/api/*.md docs/assets/*.png docs/tutorials/*.rv docs/tutorials/*/* docs/tutorials/*.json examples/*.rv examples/ai/*.rv examples/ai/*.safetensors examples/ai/*.json examples/arduino/*.rv examples/os/*.rv examples/os/*.rvp examples/iot/*.rv examples/web/*.rv examples/embedded/*.rv examples/embedded/*.rs examples/embedded/*.c examples/lantern/*.rv examples/lantern/*.json))
SDK_GUIDES += $(wildcard examples/lantern/*.rvat)
STD_FLAGS := --extern rustv_std=build/librustv_std.rlib -L build -L build/stdlib-deps
GITBOX_PORT_FILES := $(wildcard ports/gitbox/*.rv ports/gitbox/examples/*.rv ports/gitbox/gui/*.rv ports/gitbox/gui/*.desktop ports/gitbox/gui/icons/hicolor/*/apps/*.png ports/gitbox/storage/*.rs ports/gitbox/storage/*.rv ports/gitbox/compat/src/*.rs ports/gitbox/compat/tests/*.rs) ports/gitbox/compat/build.rs ports/gitbox/compat/Cargo.toml ports/gitbox/compat/Cargo.lock ports/gitbox/compat/README.md ports/gitbox/LICENSE stdlib/packages/gitbox_storage/Cargo.toml
# Track only the bootstrap files included by stdlib/lib.rs and runtime.rs.
# A frontend edit still regenerates the RustV modules below.
RUNTIME_SOURCES := $(addprefix bootstrap/,runtime.rs system.rs texture.rs inflate.rs png.rs json.rs glb.rs \
    seed_executor.rs scalar.rs pure.rs value_types.rs map_serde.rs collections.rs sets.rs maps.rs slices.rs sorting.rs exit_status.rs)
SDK_INPUTS := $(RUNTIME_SOURCES) $(wildcard ports/gitbox/storage/*.rs stdlib/packages/*/Cargo.toml stdlib/packages/*/*.rs) $(wildcard stdlib/*.rs stdlib/*/*.rs stdlib/*/Cargo.toml native/*.rs native/*.c) \
              native/Cargo.toml stdlib/Cargo.toml stdlib/Cargo.lock stdlib/modules/lfs_sync.sh stdlib/modules/lfs_ssh.py stdlib/modules/desktop.py stdlib/modules/desktop_tray.py tools/build_std.py tools/prepare_libgit2.py $(wildcard tools/patches/libgit2-*.patch)

RUST_HOST := $(shell rustc -vV | sed -n 's/^host: //p')
VENDOR_INPUTS := tools/vendor_sdk.py web/console/Cargo.lock stdlib/Cargo.lock tools/rust-import/Cargo.lock playground/Cargo.lock \
                 tools/portable-driver/Cargo.lock ports/gitbox/compat/Cargo.lock stdlib/vendor/graphics.lock stdlib/vendor/crates.txt stdlib/vendor/retired.sha256 \
                 $(wildcard stdlib/vendor/receipts.sha256 stdlib/vendor/*.crate)
IMPORT_INPUTS := $(wildcard tools/rust-import/src/*.rs) tools/rust-import/Cargo.toml tools/rust-import/Cargo.lock bootstrap/json.rs
IMPORT_INPUTS += stdlib/zip.rs stdlib/modules/sha256_stream.rs build/library_archive.rs build/compression.rs

# Verify the shared source tree once for both Cargo builds. Repeated builds
# which only compile .rv applications do not walk the source tree.
CORE_MODULES := $(addprefix build/,$(addsuffix .rs,algorithms arduino atlas autodiff bigdecimal binary buffer calendar case cbor cli collections crc cron csv_file cuid datagrid devices devicetree diff disk docopt dsp editing elf encoding error_context fat firmware forms fs fs_stream fuzzy geo glob graph grid history html http http_client http_stream humanize ids initrd io iter json json_records layout log math matrix modbus mqtt multiboot multipart music navigation neural numeric object_id option packed packet parallel parquet pcm pe physics plot psf random random_native ranges regex resample result safetensors semver sensors seq sketch source sse stats stats_table streams strokes syntax_tree system tar task tensor terminal test time tokenizer toml tracing transformer tween uefi ui unicode url uuid uuid_native vision webapp wire))
build/vendor.toml: $(VENDOR_INPUTS) $(IMPORT_INPUTS) $(SDK_INPUTS) build/toolchain.id $(CORE_MODULES) build/gitbox_research.rs build/gitbox_training_text.rs
	python3 tools/vendor_sdk.py --prepare
	touch $@

SDK_INPUTS += $(VENDOR_INPUTS) build/vendor.toml
build/rustv-import: $(IMPORT_INPUTS) build/toolchain.id build/vendor.toml
	RUSTV_CORE_DIR="$(abspath build)" \
	CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-Ctarget-feature=+crt-static" cargo build --locked --offline --config build/vendor.toml \
	    --manifest-path tools/rust-import/Cargo.toml --release --target $(RUST_HOST) --target-dir build/rust-import-target
	@set -eu; \
	staged=$$(mktemp "$(@D)/.rustv-import.XXXXXXXX"); \
	trap 'rm -f "$$staged"' EXIT; \
	install -m 755 build/rust-import-target/$(RUST_HOST)/release/rustv-import "$$staged"; \
	mv -f "$$staged" "$@"

.PHONY: bootstrap compiler sdk bench check-bootstrap FORCE
.DEFAULT_GOAL := bootstrap
SDK_HELPERS := build/cargo_build.py build/native_pack.py build/native_pack.rv build/native_libraries.py build/native_test.rv
bootstrap: build/rustv0 build/rustv-import build/sdk.version $(SDK_HELPERS)
compiler: build/rustv build/rustv-import build/sdk.version $(SDK_HELPERS)

.PHONY: compiler-os check-os
compiler-os: build/rustv-os

build/rustv-os: examples/os/compile.rv build/rustv1 build/sdk.version $(SDK_HELPERS)
	build/rustv1 build $< -o $@

# Optional x86-64 Linux check with OVMF, QEMU and GNU timeout.
check-os: compiler-os
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/buffer.rv tests/contracts/stdlib/elf.rv tests/contracts/stdlib/pe.rv tests/contracts/stdlib/uefi.rv tests/contracts/stdlib/disk.rv tests/contracts/stdlib/fat.rv tests/contracts/stdlib/initrd.rv tests/contracts/stdlib/packed.rv
	build/rustv1 run tests/uefi_qemu.rv tests/uefi_faults.rv

.PHONY: compiler-arduino
compiler-arduino: build/rustv-arduino

build/rustv-arduino: examples/arduino/compile.rv build/rustv1 build/sdk.version $(SDK_HELPERS)
	build/rustv1 build $< -o $@

# Optional Linux integration test with GNU timeout and qemu-system-avr.
.PHONY: check-arduino
check-arduino: compiler-arduino
	build/rustv1 check --fast --lib examples/arduino/blink.rv
	build/rustv1 check --fast --lib examples/arduino/register_reader.rv
	build/rustv1 check --fast --lib examples/arduino/climate.rv
	build/rustv1 check --fast --lib examples/arduino/trace.rv
	build/rustv1 check --fast --lib examples/arduino/meter.rv
	build/rustv1 check --fast --lib examples/arduino/register_bank.rv
	build/rustv1 check --fast --lib tests/fixtures/arduino_clock.rv
	build/rustv1 check --fast --lib tests/fixtures/arduino_arrays.rv
	build/rustv1 check --fast --lib tests/fixtures/arduino_choices.rv
	build/rustv1 check --fast --lib tests/fixtures/arduino_state.rv
	build/rustv-arduino uno examples/arduino/blink.rv build/blink.hex
	sed '/^host fn /d' examples/arduino/climate.rv > build/arduino-climate.rv
	build/rustv1 run tests/arduino_bus.rv build/arduino-climate.rv
	sed '/^host fn /d' examples/arduino/trace.rv > build/arduino-trace.rv
	build/rustv1 run tests/arduino_timing.rv build/arduino-trace.rv
	sed '/^host fn /d' tests/fixtures/arduino_choices.rv > build/arduino-choices.rv
	build/rustv1 run tests/arduino_uart.rv tests/arduino_once.rv build/arduino-choices.rv > build/avr-choices.ref
	sed '/^host fn /d' tests/fixtures/arduino_state.rv > build/arduino-state.rv
	build/rustv1 run tests/arduino_uart.rv tests/arduino_state.rv build/arduino-state.rv > build/avr-state.ref
	sed '/^host fn /d' examples/arduino/meter.rv > build/arduino-meter.rv
	build/rustv1 test tests/arduino_uart.rv tests/arduino_meter.rv build/arduino-meter.rv
	build/rustv1 run tests/arduino_uart.rv tests/arduino_state.rv tests/arduino_meter.rv build/arduino-meter.rv > build/avr-meter.ref
	sed '/^host fn /d' examples/arduino/register_bank.rv > build/arduino-station.rv
	build/rustv1 test tests/arduino_station.rv build/arduino-station.rv
	build/rustv1 run tests/arduino_qemu.rv
	build/rustv1 run examples/iot/climate_log.rv -- sht3x temperature build/avr-climate.out build/temperature.csv
	build/rustv1 run examples/iot/trace_report.rv -- build/avr-trace-uno.out
	build/rustv1 run examples/iot/panel_meter.rv -- build/avr-registers-uno.out

build/rustv: build/rustv1
	ln -sfn rustv1 "$@"

build/toolchain.id: FORCE
	@mkdir -p build
	@set -eu; id=$$(mktemp "$(@D)/.toolchain.XXXXXXXX"); \
	trap 'rm -f "$$id"' EXIT; \
	rustc -vV > "$$id"; chmod 644 "$$id"; \
	cmp -s "$$id" "$@" || mv -f "$$id" "$@"

# Running the docs and native builds together can start two identical
# rustc invocations. Give each linker its own object files, then install
# only a completed file. A failed build leaves the last one usable.
# Date the output at the start of the job. An edit made during codegen
# or linking must still be newer than the result on the next invocation.
define compile_staged
@set -eu; staged=$$(mktemp -d "$(@D)/.$(@F).XXXXXXXX"); \
trap 'rm -rf "$$staged"' EXIT; \
trap 'exit 1' HUP INT TERM; \
: > "$$staged/started"; \
$(1) -o "$$staged/$(@F)"; \
touch -r "$$staged/started" "$$staged/$(@F)"; \
mv -f "$$staged/$(@F)" "$@"
endef

build/rustv0: $(COMPILER_SOURCES) build/toolchain.id
	$(call compile_staged,rustc --edition=2021 bootstrap/compiler.rs)

$(STAGE1): $(COMPONENTS) build/rustv0
	$(call compile_staged,build/rustv0 emit-sync --inline $(COMPONENTS))

$(STAGE2): $(COMPONENTS) build/rustv1
	$(call compile_staged,build/rustv1 emit-sync --inline $(COMPONENTS))

build/rustv1: $(COMPILER_SOURCES) $(STAGE1)
	$(call compile_stage,)

DRIVER_LIBS = $(foreach name,rustix,--extern $(name)=build/$(filter stdlib-deps/lib$(name)-%.rlib,$(file <build/sdk-deps.list)))
build/rustv-linux-driver: export RUSTV_CORE_DIR := $(abspath build)
build/rustv-linux-driver: $(COMPILER_SOURCES) bootstrap/build_reuse.rs bootstrap/sdk_digest.rs stdlib/modules/sha256_stream.rs $(STAGE1) build/digests.rs build/sdk-deps.list
	$(call compile_stage,, -C opt-level=2 -C target-feature=+crt-static --cfg bundled_driver -L dependency=build/stdlib-deps $(DRIVER_LIBS))

build/rustv-linker: bootstrap/linux_linker.rs build/toolchain.id
	$(call compile_staged,rustc --edition=2021 -C target-feature=+crt-static $<)

build/rustv2: $(COMPILER_SOURCES) $(STAGE2)
	$(call compile_stage,-stage2)

define compile_stage
$(call compile_staged,RUSTV_SCANNER_RS="$(abspath build/scanner$(1).rs)" \
rustc --edition=2021 $(2) --cfg rv_scanner bootstrap/compiler.rs)
endef

# Preserve a generated file's timestamp when a compiler change leaves its
# contents unchanged. The sidecar records when its inputs were last checked.
# Timestamp at the start so a concurrent source edit remains newer.
define emit_source
@set -eu; checked="$@.checked"; \
if test -f "$@" && test -f "$$checked"; then \
    stale=; \
    for input in $^; do if test "$$input" -nt "$$checked"; then stale=yes; break; fi; done; \
    if test -z "$$stale"; then exit 0; fi; \
fi; \
work=$$(mktemp -d "$(@D)/.$(@F).XXXXXXXX"); \
trap 'rm -rf "$$work"' EXIT; \
trap 'exit 1' HUP INT TERM; \
: > "$$work/started"; \
$(if $(2),$(2); )\
$(1) -o "$$work/$(@F)"; \
$(if $(3),$(3); )\
if ! cmp -s "$$work/$(@F)" "$@"; then \
    touch -r "$$work/started" "$$work/$(@F)"; \
    mv -f "$$work/$(@F)" "$@"; \
fi; \
mv -f "$$work/started" "$$checked"
endef

$(CORE_MODULES): build/%.rs: core/%.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-module $(filter %.rv,$^))

build/math.rs: core/math_text.rv
build/sensors.rs: core/sensors_trace.rv
build/music.rs: core/notes.rv
build/json.rs: core/record_values.rv core/json_encode.rv
build/source.rs: compiler/scanner.rv compiler/integers.rv compiler/escapes.rv compiler/names.rv
build/arduino.rs: core/arduino_records.rv core/arduino_blocks.rv core/arduino_control.rv core/arduino_avr.rv
build/http.rs: core/http_store.rv
build/http_stream.rs: core/calendar.rv core/utc.rv core/http_date.rv core/http_content.rv core/http_response.rv core/http_tus.rv
PARQUET_FORMAT := core/parquet_layout.rv core/parquet_ipc.rv core/parquet_plain.rv core/parquet_footer.rv
PARQUET_FORMAT += core/parquet_compact.rv core/parquet_hint.rv core/parquet_types.rv core/parquet_schema.rv core/parquet_catalog.rv
PARQUET_FORMAT += core/calendar.rv core/utc.rv core/parquet_temporal.rv core/parquet_decode.rv core/parquet_levels.rv core/parquet_pages.rv core/parquet_values.rv core/parquet_rows.rv core/parquet_project.rv core/parquet_storage.rv
build/parquet.rs: $(PARQUET_FORMAT)
build/physics.rs: core/physics_contacts.rv core/physics_solver.rv
build/initrd.rs: core/cpio.rv
build/disk.rs: core/disk_tables.rv
build/fat.rs: core/fat_tables.rv
build/uefi.rs: core/uefi_serial.rv core/uefi_ata.rv core/uefi_io.rv core/uefi_timer.rv core/uefi_events.rv core/uefi_fault.rv core/uefi_link.rv
build/ui.rs: core/ui_view.rv core/ui_overlay.rv
build/autodiff.rs: core/autodiff_ops.rv core/autodiff_recurrent.rv
build/tensor.rs: core/tensor_quantized.rv core/tensor_spatial.rv
build/random.rs: core/random_host.rv

SEEDED_SOURCES := core/random_draw.rv core/seeded.rv
build/seeded.rs: $(SEEDED_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync $(SEEDED_SOURCES))

UTC_SOURCES := core/calendar.rv core/utc.rv
TIME_SOURCES := $(UTC_SOURCES) core/zone_lookup.rv
build/time.rs: $(TIME_SOURCES) core/zone_offsets.bin
TOML_SOURCES := core/calendar.rv core/toml_scalars.rv core/toml_input.rv core/toml_document.rv core/toml_edit.rv core/toml_tables.rv core/record_values.rv core/toml_value.rv core/toml_codec.rv
build/toml.rs: $(TOML_SOURCES)
build/file_time.rs: $(UTC_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync $(UTC_SOURCES))

build/file_identity.rs build/tree_walk.rs: build/%.rs: core/%.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync $<)

CLI_HELPERS := $(sort $(wildcard core/cli_*.rv))
build/url.rs: core/url_address.rv
build/tracing.rs: core/json_string.rv
build/cli.rs: $(CLI_HELPERS)
build/cuid.rs: core/cuid_state.rv core/sha3.rv
build/uuid_native.rs: core/uuid.rv core/uuid_clock.rv

DIGEST_SOURCES := core/digest_blocks.rv core/sha1.rv core/sha1_api.rv core/uuid_digest.rv core/sha256.rv core/sha256_api.rv core/auth.rv
build/digests.rs: $(DIGEST_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync $(DIGEST_SOURCES))

HTTP_POLICY := core/calendar.rv core/http_link.rv core/http_request.rv core/http_date.rv core/http_retry.rv
build/http_policy.rs: $(HTTP_POLICY) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync $(HTTP_POLICY))

build/bytes.rs: $(BYTE_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync $(BYTE_SOURCES))

ZIP_SOURCES := core/zip_layout.rv core/zip_writer.rv core/zip_reader.rv
SYNTAX_SOURCES := core/utf8_decode.rv core/syntax_lexer.rv core/syntax_arena.rv core/syntax_repair.rv \
    core/syntax_machine.rv core/syntax_walk.rv core/syntax_engine.rv core/syntax_languages.rv \
    core/syntax_external.rv core/syntax_cpp.rv core/syntax_rust.rv core/syntax_script.rv core/syntax_python.rv core/syntax_strings.rv
SYNTAX_TABLES := core/syntax_java.bin core/syntax_go.bin core/syntax_c.bin core/syntax_cpp.bin core/syntax_rust.bin core/syntax_javascript.bin core/syntax_typescript.bin core/syntax_tsx.bin core/syntax_python.bin
build/syntax_machine.rs: $(SYNTAX_SOURCES) $(SYNTAX_TABLES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --inline $(SYNTAX_SOURCES))

PARQUET_NUMBER_SOURCES := core/decimal.rv core/decimal_shortest.rv core/parquet_number.rv
build/parquet_number.rs: $(PARQUET_NUMBER_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --inline $(PARQUET_NUMBER_SOURCES))

build/local_page.rs: core/local_page.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --inline core/local_page.rv)

build/zip_writer.rs: $(ZIP_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync $(ZIP_SOURCES))

LIBRARY_ARCHIVE_SOURCES := $(ZIP_SOURCES) core/digest_blocks.rv core/sha256.rv core/sha256_api.rv core/library_archive.rv
build/library_archive.rs: $(LIBRARY_ARCHIVE_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync $(LIBRARY_ARCHIVE_SOURCES))

COMPRESSION_SOURCES := core/checksum.rv core/deflate.rv core/inflate.rv core/gzip_write.rv core/gzip_read.rv
build/compression.rs: $(COMPRESSION_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --slices $(COMPRESSION_SOURCES))

ZSTD_SOURCES := core/zstd_tables.rv core/zstd_write.rv core/zstd_bits.rv core/zstd_literals.rv \
	core/zstd_read.rv core/zstd_checksum.rv core/zstd_frame.rv core/zstd_pages.rv
build/zstandard.rs: $(ZSTD_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --slices $(ZSTD_SOURCES))

build/snappy.rs: core/snappy.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --slices $<)

build/checksum.rs: core/checksum.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --slices $<)

HASH_SOURCES := core/hash.rv core/blake3.rv core/blake3_compress.rv core/blake3_files.rv
build/hash.rs: $(HASH_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --inline $(HASH_SOURCES))

COLOR_SOURCES := core/color.rv core/color_spaces.rv core/color_gradient.rv core/color_distance.rv core/color_names.rv core/color_terminal.rv core/color_parse.rv core/color_format.rv core/random_draw.rv core/color_palette.rv
build/color.rs: $(COLOR_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync $(COLOR_SOURCES))

UNICODE_SOURCES := core/utf8_decode.rv core/unicode_properties.rv core/unicode_grapheme.rv \
    core/unicode_words.rv core/unicode_sentences.rv core/unicode_views.rv core/unicode_width.rv core/unicode_columns.rv \
    core/unicode_normalize.rv
UNICODE_TABLES := core/unicode_graphemes.bin core/unicode_words.bin core/unicode_widths.bin \
    core/unicode_forms.bin core/unicode_mappings.bin
build/unicode_text.rs: $(UNICODE_SOURCES) $(UNICODE_TABLES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --export-runtime $(UNICODE_SOURCES))

URL_SOURCES := core/unicode_properties.rv core/url_address.rv core/url_parts.rv \
    core/url_number.rv core/url_punycode.rv core/url_idna.rv core/url_host.rv core/url_path.rv \
    core/url_value.rv core/url_transport.rv core/url_scope.rv
build/url_scope.rs: $(URL_SOURCES) core/url_idna.bin core/url_mappings.bin build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --use-runtime crate::unicode::shared::rustv $(URL_SOURCES))

WEBSOCKET_SOURCES := core/digest_blocks.rv core/sha1.rv core/websocket_upgrade.rv core/websocket_frame.rv
build/websocket.rs: $(WEBSOCKET_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync $(WEBSOCKET_SOURCES))

TASK_STATE := core/task_state.rv core/task_schedule.rv
build/task_state.rs: $(TASK_STATE) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --inline $(TASK_STATE))

build/stats_series.rs: core/stats_series.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --use-runtime crate::unicode::shared::rustv $<)

build/fs_read.rs: core/fs_read.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --use-runtime crate::fs_read $<)

build/io_read.rs: core/io_read.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --use-runtime crate::io::read $<)

build/io_write.rs: core/io_write.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --use-runtime crate::io::publish $<)

build/io_frame.rs: core/io_frame.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --use-runtime crate::native_core::rustv $<)

build/error.rs: core/error.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --use-runtime crate::error $<)

JSON_SCAN_SOURCES := core/utf8_decode.rv core/json_string.rv core/json_path.rv core/json_scan.rv core/json_raw.rv core/json_stream.rv core/storage.rv core/storage_list.rv \
	core/json_value.rv core/decimal.rv core/json_numbers.rv core/json_parse.rv core/json_typed.rv core/json_access.rv core/json_compact.rv core/desktop_messages.rv core/vault_json.rv core/service_json.rv
build/json_scan.rs: $(JSON_SCAN_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --use-runtime crate::unicode::shared::rustv $(JSON_SCAN_SOURCES))

REGEX_TEMPLATE_SOURCES := core/byte_search.rv core/utf8_decode.rv core/regex_template.rv \
    core/regex_unicode.rv core/regex_ranges.rv core/regex_escape.rv core/regex_class.rv \
    core/regex_groups.rv core/regex_parse.rv core/regex_program.rv core/regex_assert.rv \
    core/regex_search.rv core/regex_filter.rv core/regex_runs.rv core/regex_api.rv core/regex_rewrite.rv
build/regex_template.rs: $(REGEX_TEMPLATE_SOURCES) core/unicode_regex.bin build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --inline $(REGEX_TEMPLATE_SOURCES))

CSV_SOURCES := core/csv.rv core/csv_columns.rv core/byte_integer.rv core/csv_cursor.rv core/decimal.rv core/decimal_shortest.rv core/csv_float.rv core/csv_input.rv core/csv_output.rv
build/csv.rs: $(CSV_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --inline $(CSV_SOURCES))

RASTER_SOURCES := core/raster.rv core/raster_resize.rv core/raster_format.rv core/raster_qoi.rv \
	core/raster_png.rv core/raster_png_write.rv core/raster_farbfeld.rv core/raster_tga.rv \
	core/raster_pnm.rv core/raster_dds.rv core/raster_hdr.rv core/raster_ico.rv \
	core/raster_gif.rv core/raster_palette.rv core/raster_gif_write.rv core/raster_jpeg.rv \
	core/raster_jpeg_layout.rv core/raster_jpeg_tables.rv core/raster_jpeg_dct.rv core/raster_jpeg_scan.rv \
	core/raster_jpeg_pixels.rv core/raster_jpeg_write.rv core/raster_tiff.rv core/raster_tiff_layout.rv \
	core/raster_lzw.rv core/raster_tiff_write.rv core/raster_webp.rv core/raster_webp_prefix.rv \
	core/raster_webp_lossless.rv core/raster_webp_transform.rv core/raster_webp_codes.rv core/raster_webp_write.rv \
	core/raster_vp8.rv core/raster_vp8_modes.rv core/raster_vp8_tables.rv core/raster_vp8_frame.rv \
	core/raster_vp8_predict.rv core/raster_vp8_transform.rv core/raster_vp8_filter.rv core/raster_vp8_pixels.rv \
	core/raster_exr.rv core/raster_exr_header.rv core/raster_exr_layout.rv core/raster_exr_zip.rv \
	core/raster_exr_write.rv core/raster_piz.rv core/raster_exr_huffman.rv core/raster_exr_b44.rv \
	core/raster_dwa.rv core/raster_dwa_rules.rv core/raster_dwa_groups.rv core/raster_dwa_dct.rv \
	core/raster_avif.rv core/raster_avif_boxes.rv core/raster_av1_headers.rv core/raster_av1_stream.rv \
	core/raster_av1_tiles.rv core/raster_av1_transform.rv core/raster_av1_coefficients.rv core/raster_av1_range.rv \
	core/raster_av1_tables.rv core/inflate.rv core/deflate.rv core/checksum.rv \
	core/gzip_read.rv core/raster_svg.rv core/raster_svg_colors.rv core/raster_svg_css.rv \
	core/raster_svg_curve.rv core/raster_svg_dashes.rv core/raster_svg_draw.rv core/raster_svg_edges.rv \
	core/raster_svg_filter.rv core/raster_svg_filter_blend.rv core/raster_svg_filter_blur.rv core/raster_svg_filter_lighting.rv \
	core/raster_svg_filter_matrix.rv core/raster_svg_filter_noise.rv core/raster_svg_filter_pass.rv core/raster_svg_filter_pixels.rv \
	core/raster_svg_filter_samples.rv core/raster_svg_gradient.rv core/raster_svg_layers.rv core/raster_svg_markers.rv \
	core/raster_svg_matrix.rv core/raster_svg_numbers.rv core/raster_svg_paint.rv core/raster_svg_palette.rv \
	core/raster_svg_path.rv core/raster_svg_pattern.rv core/raster_svg_scan.rv core/raster_svg_shape.rv \
	core/raster_svg_stroke.rv core/raster_svg_styles.rv core/raster_svg_tokens.rv core/raster_svg_xml.rv
build/raster.rs: $(RASTER_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --inline $(RASTER_SOURCES))

QR_SOURCES := core/qr.rv core/qr_data.rv core/qr_ecc.rv core/qr_grid.rv \
	core/qr_repair.rv core/qr_decode.rv core/qr_threshold.rv core/qr_finder.rv \
	core/qr_groups.rv core/qr_project.rv core/qr_scan.rv
build/qr.rs: $(QR_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --inline $(QR_SOURCES))

# The full SDK builds audio in a separate crate.
build/audio.rs: core/audio.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync $<)

# Export one private runtime for synchronous standard library modules.
NATIVE_CORE := build/archive.rs build/csv_index.rs build/fsevents.rs build/fs_paths.rs build/fs_write.rs build/inotify.rs build/json_snapshot.rs build/random_stream.rs build/vault.rs build/wav.rs build/watch_snapshot.rs build/watch_windows.rs build/windows_arguments.rs build/xml.rs
SERVICE_SOURCES := core/service_policy.rv core/service.rv
build/service.rs: $(SERVICE_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --use-runtime crate::native_core::rustv $(SERVICE_SOURCES))

build/native_core.rs: core/native_core.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --export-runtime $<)

STATS_COLUMNS := core/stats_columns.rv core/table_summary.rv core/decimal.rv core/byte_integer.rv core/stats_fields.rv
build/stats_columns.rs: $(STATS_COLUMNS) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --use-runtime crate::native_core::rustv $(STATS_COLUMNS))

GLOB_WALK_SOURCES := core/glob_walk.rv core/glob_cursor.rv
build/glob_walk.rs: $(GLOB_WALK_SOURCES) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --use-runtime crate::native_core::rustv $(GLOB_WALK_SOURCES))

$(NATIVE_CORE): build/%.rs: core/%.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --use-runtime crate::native_core::rustv $<)

SDL_KERNELS := $(sort $(wildcard stdlib/sdl/src/*.rv)) core/mesh.rv core/ink.rv core/stamp.rv
SDL_SUPPORT := stdlib/sdl.lock $(wildcard stdlib/sdl/LICENSE*.txt) tools/rustv_sdl.py tools/game_sources.py
build/sdl_slices.rs: $(SDL_KERNELS) $(SDL_SUPPORT) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --slices $(SDL_KERNELS),python3 tools/rustv_sdl.py)

SDK_INPUTS += tools/sdk_packages.py
SDK_PACKAGES := $(patsubst stdlib/packages/%/Cargo.toml,build/packages/lib%.rlib,$(wildcard stdlib/packages/*/Cargo.toml)) \
	build/packages/gitbox_storage.sha256
HOST_MANIFEST := build/packages/host-libraries.txt
HOST_RLIBS = $(addprefix build/stdlib-deps/,$(filter %.rlib,$(file <$(HOST_MANIFEST))))
GITBOX_STORAGE_MODULES := research binary checkouts
GITBOX_STORAGE_RS := $(addprefix build/gitbox_,$(addsuffix .rs,$(GITBOX_STORAGE_MODULES)))

$(GITBOX_STORAGE_RS): build/gitbox_%.rs: ports/gitbox/storage/%.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-module $<)

build/gitbox_training_text.rs: ports/gitbox/training_text.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-module $<)

SDK_ARTIFACTS := $(addprefix build/,$(LIBRARIES)) $(SDK_PACKAGES) $(HOST_MANIFEST) build/sdk-deps.list
SDK_SUPPORT := build/service.rs build/stats_series.rs build/fs_read.rs build/io_read.rs build/io_write.rs build/io_frame.rs build/error.rs build/json_scan.rs build/regex_template.rs build/seeded.rs build/color.rs build/csv.rs build/unicode_text.rs build/qr.rs build/raster.rs build/audio.rs build/file_time.rs build/file_identity.rs build/tree_walk.rs build/http_policy.rs
SDK_SUPPORT += build/sdl_slices.rs build/bytes.rs build/checksum.rs build/hash.rs build/compression.rs build/zstandard.rs build/snappy.rs build/digests.rs build/native_core.rs
SDK_SUPPORT += build/syntax_machine.rs build/parquet_number.rs build/local_page.rs build/websocket.rs build/url_scope.rs build/task_state.rs build/zip_writer.rs build/stats_columns.rs build/glob_walk.rs $(NATIVE_CORE) $(GITBOX_STORAGE_RS) build/gitbox_training_text.rs
$(SDK_ARTIFACTS) &: $(SDK_INPUTS) $(CORE_MODULES) $(SDK_SUPPORT)
	@set -eu; started=$$(mktemp build/.sdk-start.XXXXXXXX); \
	trap 'rm -f "$$started"' EXIT; \
	python3 tools/build_std.py; \
	for output in $(SDK_ARTIFACTS); do test -f "$$output"; done; \
	touch -c -r "$$started" $(SDK_ARTIFACTS)

build/lantern.rs: $(wildcard core/lantern*.rv) core/texture_pixel.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-module $(filter %.rv,$^),,\
	    (echo 'use rustv_std::prelude::*;'; cat "$$work/$(@F)") > "$$work/header"; mv "$$work/header" "$$work/$(@F)")

build/librustv_lantern.rlib: build/lantern.rs build/librustv_std.rlib build/librustv_modules.rlib
	$(call compile_staged,rustc --edition=2021 -A unused -A nonstandard_style --crate-type=rlib --crate-name rustv_lantern $(STD_FLAGS) --extern rustv_modules=build/librustv_modules.rlib $<)

$(SDK_HELPERS): build/%: tools/%
	mkdir -p build
	cp $< $@

build/sdk.version: Makefile $(SDK_PACKAGES) $(HOST_MANIFEST) $(addprefix build/,$(SDK_LIBS)) build/toolchain.id
	@set -eu; version=$$(mktemp "$(@D)/.sdk.version.XXXXXXXX"); \
	trap 'rm -f "$$version"' EXIT; \
	(cat build/toolchain.id; if rustc -Zthreads=2 --print cfg >/dev/null 2>&1; then echo parallel-frontend; fi; sha256sum $(SDK_PACKAGES) $(HOST_MANIFEST) $(HOST_RLIBS) $(addprefix build/,$(SDK_LIBS))) > "$$version"; \
	chmod 644 "$$version"; mv -f "$$version" "$@"

sdk: compiler compiler-arduino compiler-os build/sdk-deps.list
	tar -C build -czf build/rustv-sdk.tar.gz rustv rustv1 rustv-import rustv-arduino rustv-os sdk.version $(notdir $(SDK_HELPERS)) $(SDK_LIBS) -T build/sdk-deps.list -C .. VERSION LICENSE README.md $(SDK_GUIDES) $(GITBOX_PORT_FILES)

bench: compiler
	python3 tools/bench.py

.PHONY: bench-native bench-updates bench-startup
bench-native: compiler
	python3 tools/bench_native.py

bench-updates: compiler
	python3 tools/bench_native.py --updates

bench-startup: compiler
	python3 tools/bench_native.py --startup

.PHONY: bench-frontend
bench-frontend: build/rustv2
	python3 tools/bench_frontend.py

.PHONY: vsix
vsix:
	python3 tools/package_extension.py

.PHONY: docs-toolchain docs lantern-starters check-docs check-docs-api
docs-toolchain:
	python3 tools/build_web_frontend.py --fetch

WEB_SDK_SOURCES := native/polygons.rs native/replay_format.rs native/clips.rs build/sound.rs $(wildcard playground/*.rs) playground/Cargo.toml playground/Cargo.lock $(addprefix stdlib/modules/,auth.rs cli.rs color.rs csv_format.rs docopt.rs hash.rs json_value.rs record_values.rs qr.rs raster.rs raster_filters.rs sdl.rs sdl_bitmap.rs sdl_stream.rs sdl_audio_stream.rs sdl_wave.rs sdl_mesh.rs sdl_draw.rs sdl_index.rs sdl_pixels.rs sdl_stamp.rs stats.rs stats_series.rs storage.rs toml.rs uuid.rs) bootstrap/texture.rs
WEB_SDK_SOURCES += $(addprefix stdlib/modules/,bytes.rs byte_storage.rs byte_segments.rs url.rs seq.rs seq_types.rs) build/cli.rs build/docopt.rs build/grid.rs build/seq.rs
WEB_SDK_SOURCES += build/encoding.rs build/url.rs build/url_scope.rs build/uuid.rs
WEB_SDK_SOURCES += native/light_pass.rs build/light_pass.rs build/csv.rs build/unicode_text.rs build/toml.rs build/color.rs build/qr.rs build/raster.rs
WEB_SDK_SOURCES += stdlib/modules/stats_types.rs build/stats_series.rs
WEB_SDK_SOURCES += stdlib/modules/error.rs stdlib/modules/error_host.rs build/error_context.rs build/error.rs
WEB_SDK_SOURCES += stdlib/modules/text_values.rs
WEB_SDK_SOURCES += stdlib/modules/math_values.rs build/math.rs
WEB_SDK_SOURCES += stdlib/modules/tracing.rs stdlib/modules/tracing_types.rs build/tracing.rs
WEB_SDK_SOURCES += stdlib/modules/json_scan.rs stdlib/modules/json_model.rs build/json_scan.rs build/json.rs
WEB_SDK_SOURCES += stdlib/modules/json_input.rs stdlib/modules/json_tree.rs stdlib/modules/json_typed.rs stdlib/modules/json_stream.rs stdlib/modules/json_events.rs
WEB_SDK_SOURCES += stdlib/modules/regex_text.rs build/regex.rs build/regex_template.rs
WEB_SDK_SOURCES += stdlib/modules/seeded.rs build/random.rs build/seeded.rs
build/light_pass.rs: core/light_pass.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --slices $<)

build/sound.rs: core/sound.rv core/notes.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-sync --slices $(filter %.rv,$^))

LANTERN_API := $(sort $(wildcard native/lantern/*.rv))
build/lantern_api.rs: $(LANTERN_API) build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-module $(LANTERN_API))

# Public types for checks and a fail-on-use interface for isolated tests.
# Keep the private generation directory out of the SDK's library checksums.
build/librustv_visual_check.rmeta build/librustv_visual_check.rlib &: tools/lantern_interface.py $(wildcard native/*.rs) build/lantern_api.rs build/librustv_lantern.rlib Makefile
	@set -eu; \
	work=$$(mktemp -d "$(@D)/.rustv-interface.XXXXXXXX"); \
	trap 'rm -rf "$$work"' EXIT; \
	python3 tools/lantern_interface.py > "$$work/interface.rs"; \
	cp build/lantern_api.rs "$$work/"; \
	rustc --edition=2021 --crate-type=lib --crate-name rustv_visual_check --emit=metadata,link $(STD_FLAGS) \
	    --remap-path-prefix "$$work=build/rustv-interface" \
	    --extern rustv_modules=build/librustv_modules.rlib --extern rustv_lantern=build/librustv_lantern.rlib \
	    "$$work/interface.rs" --out-dir "$$work"; \
	mv -f "$$work/librustv_visual_check.rmeta" "$(@D)/"; \
	mv -f "$$work/librustv_visual_check.rlib" "$(@D)/"

build/lantern_art.rs: core/lantern_art.rv core/lantern_math.rv core/lantern_burst.rv core/lantern_sparks.rv build/rustv0 Makefile
	$(call emit_source,build/rustv0 emit-module $(filter %.rv,$^))

build/rustv-frontend.wasm: $(COMPILER_SOURCES) $(STAGE1) $(WEB_SDK_SOURCES) build/lantern_art.rs build/sdl_slices.rs build/bytes.rs build/checksum.rs build/hash.rs build/digests.rs build/vendor.toml tools/build_web_frontend.py
	python3 tools/build_web_frontend.py

docs: build/rustv-frontend.wasm build/rustv0
	python3 tools/build_docs.py

lantern-starters: docs
	python3 tools/build_lantern_gallery.py --playground

check-docs: docs compiler
	python3 tools/target_matrix.py --playground build/site/compiled/playground.json
	rustc --edition=2021 --test tests/polygons.rs -o build/test-polygons
	build/test-polygons
	python3 tests/docs_read.py
	node tests/sprites.cjs
	node tests/tiles.cjs
	node tests/targets.cjs
	node tests/browser_fixtures.cjs
	python3 tests/language_programs.py --playground
	node tests/typed_json.cjs
	node tests/tuples.cjs
	node tests/loop_values.cjs
	node tests/try_blocks.cjs
	node tests/collection_literals.cjs
	node tests/map_operations.cjs
	node tests/type_aliases.cjs
	node tests/type_arguments.cjs
	node tests/named_arguments.cjs
	node tests/playground_tests.cjs
	node tests/lantern_starters.cjs
	node tests/editor_games.cjs
	node tests/melody.cjs
	node tests/completion.cjs
	node tests/tune.cjs
	node tests/docs_api.cjs
	node tests/local_modules.cjs
	node tests/generic_bounds.cjs
	node tests/pattern_captures.cjs
	node tests/trace.cjs
	node tests/lesson_checks.cjs
	python3 tests/lesson_checks.py
	python3 tests/exercises.py
	python3 tests/playground_export.py
	node tests/web_console.cjs build/rustv1
	python3 tests/docs.py
	node tests/lantern_raster.cjs

check-docs-api: docs compiler
	node tests/docs_api.cjs
	python3 tests/docs_api.py

ifneq ($(strip $(LANTERN_ENGINE_DIR)),)
check-docs check-docs-api: compiler-lantern
endif

# The standalone probe harness exercises internal C adapter failure paths.
build/librustv_sys.rlib: native/sys.rs native/statvfs.c build/toolchain.id
	$(CC) -std=c99 -O2 -c native/statvfs.c -o build/rvstat.o
	$(AR) rcs build/librvstat.a build/rvstat.o
	rustc --edition=2021 --crate-type=rlib --crate-name rustv_sys -L native=build native/sys.rs -o $@

.PHONY: bootstrap-report
bootstrap-report: build/rustv2
	python3 tools/bootstrap_report.py

check-bootstrap: compiler build/rustv2 build/sound.rs build/light_pass.rs build/lantern_api.rs bootstrap-report
	python3 tests/release_consistency.py
	build/rustv2 emit-module $(LANTERN_API) -o build/lantern_api-stage2.rs
	cmp build/lantern_api.rs build/lantern_api-stage2.rs
	@set -e; for module in $(GITBOX_STORAGE_MODULES); do \
		build/rustv2 emit-module ports/gitbox/storage/$$module.rv -o build/gitbox_$$module-stage2.rs; \
		cmp build/gitbox_$$module.rs build/gitbox_$$module-stage2.rs; \
	done
	build/rustv2 emit-module ports/gitbox/training_text.rv -o build/gitbox_training_text-stage2.rs
	cmp build/gitbox_training_text.rs build/gitbox_training_text-stage2.rs
	build/rustv2 build ports/gitbox/training_text.rv tests/gitbox_training_text.rv -o build/test-gitbox-training-text
	build/test-gitbox-training-text
	build/rustv2 emit-module core/tween.rv -o build/tween-stage2.rs
	cmp build/tween.rs build/tween-stage2.rs
	build/rustv2 emit-module core/tracing.rv core/json_string.rv -o build/tracing-stage2.rs
	cmp build/tracing.rs build/tracing-stage2.rs
	build/rustv2 emit-module core/log.rv -o build/log-stage2.rs
	cmp build/log.rs build/log-stage2.rs
	build/rustv2 emit-module core/unicode.rv -o build/unicode-stage2.rs
	cmp build/unicode.rs build/unicode-stage2.rs
	build/rustv2 emit-sync --export-runtime $(UNICODE_SOURCES) -o build/unicode_text-stage2.rs
	cmp build/unicode_text.rs build/unicode_text-stage2.rs
	build/rustv2 emit-module core/url.rv core/url_address.rv -o build/url-stage2.rs
	cmp build/url.rs build/url-stage2.rs
	build/rustv2 emit-sync --use-runtime crate::unicode::shared::rustv $(URL_SOURCES) -o build/url_scope-stage2.rs
	cmp build/url_scope.rs build/url_scope-stage2.rs
	build/rustv2 emit-sync --inline core/local_page.rv -o build/local_page-stage2.rs
	cmp build/local_page.rs build/local_page-stage2.rs
	build/rustv2 emit-sync $(WEBSOCKET_SOURCES) -o build/websocket-stage2.rs
	cmp build/websocket.rs build/websocket-stage2.rs
	build/rustv2 emit-module core/encoding.rv -o build/encoding-stage2.rs
	cmp build/encoding.rs build/encoding-stage2.rs
	build/rustv2 emit-module core/editing.rv -o build/editing-stage2.rs
	cmp build/editing.rs build/editing-stage2.rs
	build/rustv2 emit-module core/graph.rv -o build/graph-stage2.rs
	cmp build/graph.rs build/graph-stage2.rs
	build/rustv2 emit-module core/algorithms.rv -o build/algorithms-stage2.rs
	cmp build/algorithms.rs build/algorithms-stage2.rs
	build/rustv2 emit-module core/binary.rv -o build/binary-stage2.rs
	cmp build/binary.rs build/binary-stage2.rs
	build/rustv2 emit-module core/ranges.rv -o build/ranges-stage2.rs
	cmp build/ranges.rs build/ranges-stage2.rs
	build/rustv2 emit-module core/io.rv -o build/io-stage2.rs
	cmp build/io.rs build/io-stage2.rs
	build/rustv2 emit-module core/iter.rv -o build/iter-stage2.rs
	cmp build/iter.rs build/iter-stage2.rs
	build/rustv2 emit-module core/json.rv core/record_values.rv core/json_encode.rv -o build/json-stage2.rs
	cmp build/json.rs build/json-stage2.rs
	build/rustv2 emit-module core/json_records.rv -o build/json_records-stage2.rs
	cmp build/json_records.rs build/json_records-stage2.rs
	build/rustv2 emit-sync --use-runtime crate::native_core::rustv $(SERVICE_SOURCES) -o build/service-stage2.rs
	cmp build/service.rs build/service-stage2.rs
	build/rustv2 emit-sync --use-runtime crate::unicode::shared::rustv $(JSON_SCAN_SOURCES) -o build/json_scan-stage2.rs
	cmp build/json_scan.rs build/json_scan-stage2.rs
	build/rustv2 emit-sync --use-runtime crate::error core/error.rv -o build/error-stage2.rs
	cmp build/error.rs build/error-stage2.rs
	build/rustv2 emit-sync --use-runtime crate::fs_read core/fs_read.rv -o build/fs_read-stage2.rs
	cmp build/fs_read.rs build/fs_read-stage2.rs
	build/rustv2 emit-sync --use-runtime crate::io::read core/io_read.rv -o build/io_read-stage2.rs
	cmp build/io_read.rs build/io_read-stage2.rs
	build/rustv2 emit-sync --use-runtime crate::io::publish core/io_write.rv -o build/io_write-stage2.rs
	cmp build/io_write.rs build/io_write-stage2.rs
	build/rustv2 emit-sync --use-runtime crate::native_core::rustv core/io_frame.rv -o build/io_frame-stage2.rs
	cmp build/io_frame.rs build/io_frame-stage2.rs
	build/rustv2 emit-module core/error_context.rv -o build/error_context-stage2.rs
	cmp build/error_context.rs build/error_context-stage2.rs
	build/rustv2 emit-module core/matrix.rv -o build/matrix-stage2.rs
	cmp build/matrix.rs build/matrix-stage2.rs
	build/rustv2 emit-module core/fat.rv core/fat_tables.rv -o build/fat-stage2.rs
	cmp build/fat.rs build/fat-stage2.rs
	build/rustv2 emit-module core/atlas.rv -o build/atlas-stage2.rs
	cmp build/atlas.rs build/atlas-stage2.rs
	build/rustv2 emit-module core/vision.rv -o build/vision-stage2.rs
	cmp build/vision.rs build/vision-stage2.rs
	build/rustv2 emit-module core/strokes.rv -o build/strokes-stage2.rs
	cmp build/strokes.rs build/strokes-stage2.rs
	build/rustv2 emit-module core/psf.rv -o build/psf-stage2.rs
	cmp build/psf.rs build/psf-stage2.rs
	build/rustv2 emit-module core/tar.rv -o build/tar-stage2.rs
	cmp build/tar.rs build/tar-stage2.rs
	build/rustv2 emit-module core/multiboot.rv -o build/multiboot-stage2.rs
	cmp build/multiboot.rs build/multiboot-stage2.rs
	build/rustv2 emit-module core/devicetree.rv -o build/devicetree-stage2.rs
	cmp build/devicetree.rs build/devicetree-stage2.rs
	build/rustv2 emit-module core/calendar.rv -o build/calendar-stage2.rs
	cmp build/calendar.rs build/calendar-stage2.rs
	build/rustv2 emit-module core/cron.rv -o build/cron-stage2.rs
	cmp build/cron.rs build/cron-stage2.rs
	build/rustv2 emit-module core/case.rv -o build/case-stage2.rs
	cmp build/case.rs build/case-stage2.rs
	build/rustv2 emit-module core/sketch.rv -o build/sketch-stage2.rs
	cmp build/sketch.rs build/sketch-stage2.rs
	build/rustv2 emit-module core/diff.rv -o build/diff-stage2.rs
	cmp build/diff.rs build/diff-stage2.rs
	build/rustv2 emit-module core/humanize.rv -o build/humanize-stage2.rs
	cmp build/humanize.rs build/humanize-stage2.rs
	build/rustv2 emit-module core/fuzzy.rv -o build/fuzzy-stage2.rs
	cmp build/fuzzy.rs build/fuzzy-stage2.rs
	build/rustv2 emit-module core/semver.rv -o build/semver-stage2.rs
	cmp build/semver.rs build/semver-stage2.rs
	build/rustv2 emit-module core/cbor.rv -o build/cbor-stage2.rs
	cmp build/cbor.rs build/cbor-stage2.rs
	build/rustv2 emit-module core/crc.rv -o build/crc-stage2.rs
	cmp build/crc.rs build/crc-stage2.rs
	build/rustv2 emit-module core/bigdecimal.rv -o build/bigdecimal-stage2.rs
	cmp build/bigdecimal.rs build/bigdecimal-stage2.rs
	build/rustv2 emit-module core/packet.rv -o build/packet-stage2.rs
	cmp build/packet.rs build/packet-stage2.rs
	build/rustv2 emit-module core/syntax_tree.rv -o build/syntax_tree-stage2.rs
	cmp build/syntax_tree.rs build/syntax_tree-stage2.rs
	build/rustv2 emit-sync --inline $(SYNTAX_SOURCES) -o build/syntax_machine-stage2.rs
	cmp build/syntax_machine.rs build/syntax_machine-stage2.rs
	build/rustv2 emit-module core/plot.rv -o build/plot-stage2.rs
	cmp build/plot.rs build/plot-stage2.rs
	build/rustv2 emit-module core/dsp.rv -o build/dsp-stage2.rs
	cmp build/dsp.rs build/dsp-stage2.rs
	build/rustv2 emit-module core/transformer.rv -o build/transformer-stage2.rs
	cmp build/transformer.rs build/transformer-stage2.rs
	build/rustv2 emit-module core/http_stream.rv core/calendar.rv core/utc.rv core/http_date.rv core/http_content.rv core/http_response.rv core/http_tus.rv -o build/http_stream-stage2.rs
	cmp build/http_stream.rs build/http_stream-stage2.rs
	build/rustv2 emit-module core/tokenizer.rv -o build/tokenizer-stage2.rs
	cmp build/tokenizer.rs build/tokenizer-stage2.rs
	build/rustv2 emit-module core/packed.rv -o build/packed-stage2.rs
	cmp build/packed.rs build/packed-stage2.rs
	build/rustv2 emit-module core/parquet.rv $(PARQUET_FORMAT) -o build/parquet-stage2.rs
	cmp build/parquet.rs build/parquet-stage2.rs
	build/rustv2 emit-sync --inline $(PARQUET_NUMBER_SOURCES) -o build/parquet_number-stage2.rs
	cmp build/parquet_number.rs build/parquet_number-stage2.rs
	python3 tests/parquet_numbers.py
	build/rustv2 emit-module core/sensors.rv core/sensors_trace.rv -o build/sensors-stage2.rs
	cmp build/sensors.rs build/sensors-stage2.rs
	build/rustv2 emit-module core/datagrid.rv -o build/datagrid-stage2.rs
	cmp build/datagrid.rs build/datagrid-stage2.rs
	build/rustv2 emit-module core/sse.rv -o build/sse-stage2.rs
	cmp build/sse.rs build/sse-stage2.rs
	build/rustv2 emit-module core/multipart.rv -o build/multipart-stage2.rs
	cmp build/multipart.rs build/multipart-stage2.rs
	build/rustv2 emit-module core/physics.rv core/physics_contacts.rv core/physics_solver.rv -o build/physics-stage2.rs
	cmp build/physics.rs build/physics-stage2.rs
	build/rustv2 emit-module core/safetensors.rv -o build/safetensors-stage2.rs
	cmp build/safetensors.rs build/safetensors-stage2.rs
	build/rustv2 emit-module core/autodiff.rv core/autodiff_ops.rv core/autodiff_recurrent.rv -o build/autodiff-stage2.rs
	cmp build/autodiff.rs build/autodiff-stage2.rs
	build/rustv2 emit-module core/initrd.rv core/cpio.rv -o build/initrd-stage2.rs
	cmp build/initrd.rs build/initrd-stage2.rs
	build/rustv2 emit-module core/disk.rv core/disk_tables.rv -o build/disk-stage2.rs
	cmp build/disk.rs build/disk-stage2.rs
	build/rustv2 emit-module core/buffer.rv -o build/buffer-stage2.rs
	cmp build/buffer.rs build/buffer-stage2.rs
	build/rustv2 emit-module core/elf.rv -o build/elf-stage2.rs
	cmp build/elf.rs build/elf-stage2.rs
	build/rustv2 emit-module core/pe.rv -o build/pe-stage2.rs
	cmp build/pe.rs build/pe-stage2.rs
	build/rustv2 emit-module core/uefi.rv core/uefi_serial.rv core/uefi_ata.rv core/uefi_io.rv core/uefi_timer.rv core/uefi_events.rv core/uefi_fault.rv core/uefi_link.rv -o build/uefi-stage2.rs
	cmp build/uefi.rs build/uefi-stage2.rs
	build/rustv2 emit-module core/arduino.rv core/arduino_records.rv core/arduino_blocks.rv core/arduino_control.rv core/arduino_avr.rv -o build/arduino-stage2.rs
	cmp build/arduino.rs build/arduino-stage2.rs
	build/rustv2 emit-module core/firmware.rv -o build/firmware-stage2.rs
	cmp build/firmware.rs build/firmware-stage2.rs
	build/rustv2 emit-module core/source.rv compiler/scanner.rv compiler/integers.rv compiler/escapes.rv compiler/names.rv -o build/source-stage2.rs
	cmp build/source.rs build/source-stage2.rs
	build/rustv2 emit-module core/modbus.rv -o build/modbus-stage2.rs
	cmp build/modbus.rs build/modbus-stage2.rs
	build/rustv2 emit-module core/mqtt.rv -o build/mqtt-stage2.rs
	cmp build/mqtt.rs build/mqtt-stage2.rs
	build/rustv2 emit-module core/wire.rv -o build/wire-stage2.rs
	cmp build/wire.rs build/wire-stage2.rs
	build/rustv2 emit-module core/devices.rv -o build/devices-stage2.rs
	cmp build/devices.rs build/devices-stage2.rs
	build/rustv2 emit-module core/html.rv -o build/html-stage2.rs
	cmp build/html.rs build/html-stage2.rs
	build/rustv2 emit-module core/webapp.rv -o build/webapp-stage2.rs
	cmp build/webapp.rs build/webapp-stage2.rs
	build/rustv2 emit-module core/ui.rv core/ui_view.rv core/ui_overlay.rv -o build/ui-stage2.rs
	cmp build/ui.rs build/ui-stage2.rs
	build/rustv2 emit-module core/layout.rv -o build/layout-stage2.rs
	cmp build/layout.rs build/layout-stage2.rs
	build/rustv2 emit-module core/forms.rv -o build/forms-stage2.rs
	cmp build/forms.rs build/forms-stage2.rs
	build/rustv2 emit-module core/navigation.rv -o build/navigation-stage2.rs
	cmp build/navigation.rs build/navigation-stage2.rs
	build/rustv2 emit-module core/neural.rv -o build/neural-stage2.rs
	cmp build/neural.rs build/neural-stage2.rs
	build/rustv2 emit-module core/tensor.rv core/tensor_quantized.rv core/tensor_spatial.rv -o build/tensor-stage2.rs
	cmp build/tensor.rs build/tensor-stage2.rs
	build/rustv2 emit-module core/numeric.rv -o build/numeric-stage2.rs
	cmp build/numeric.rs build/numeric-stage2.rs
	build/rustv2 emit-module core/streams.rv -o build/streams-stage2.rs
	cmp build/streams.rs build/streams-stage2.rs
	build/rustv2 emit-module core/parallel.rv -o build/parallel-stage2.rs
	cmp build/parallel.rs build/parallel-stage2.rs
	build/rustv2 emit-module core/option.rv -o build/option-stage2.rs
	cmp build/option.rs build/option-stage2.rs
	build/rustv2 emit-module core/result.rv -o build/result-stage2.rs
	cmp build/result.rs build/result-stage2.rs
	build/rustv2 emit-module core/ids.rv -o build/ids-stage2.rs
	cmp build/ids.rs build/ids-stage2.rs
	build/rustv2 emit-module core/object_id.rv -o build/object_id-stage2.rs
	cmp build/object_id.rs build/object_id-stage2.rs
	build/rustv2 emit-module core/cuid.rv core/cuid_state.rv core/sha3.rv -o build/cuid-stage2.rs
	cmp build/cuid.rs build/cuid-stage2.rs
	build/rustv2 emit-module core/uuid.rv -o build/uuid-stage2.rs
	cmp build/uuid.rs build/uuid-stage2.rs
	build/rustv2 emit-module core/uuid_native.rv core/uuid.rv core/uuid_clock.rv -o build/uuid_native-stage2.rs
	cmp build/uuid_native.rs build/uuid_native-stage2.rs
	build/rustv2 emit-module core/task.rv -o build/task-stage2.rs
	cmp build/task.rs build/task-stage2.rs
	build/rustv2 emit-sync --inline $(TASK_STATE) -o build/task_state-stage2.rs
	cmp build/task_state.rs build/task_state-stage2.rs
	build/rustv2 emit-module core/system.rv -o build/system-stage2.rs
	cmp build/system.rs build/system-stage2.rs
	build/rustv2 emit-module core/stats.rv -o build/stats-stage2.rs
	cmp build/stats.rs build/stats-stage2.rs
	build/rustv2 emit-sync --use-runtime crate::unicode::shared::rustv core/stats_series.rv -o build/stats_series-stage2.rs
	cmp build/stats_series.rs build/stats_series-stage2.rs
	build/rustv2 emit-module core/stats_table.rv -o build/stats_table-stage2.rs
	cmp build/stats_table.rs build/stats_table-stage2.rs
	build/rustv2 emit-module core/terminal.rv -o build/terminal-stage2.rs
	cmp build/terminal.rs build/terminal-stage2.rs
	build/rustv2 emit-module core/toml.rv $(TOML_SOURCES) -o build/toml-stage2.rs
	cmp build/toml.rs build/toml-stage2.rs
	build/rustv2 emit-sync $(SEEDED_SOURCES) -o build/seeded-stage2.rs
	cmp build/seeded.rs build/seeded-stage2.rs
	build/rustv2 emit-module core/random.rv core/random_host.rv -o build/random-stage2.rs
	cmp build/random.rs build/random-stage2.rs
	build/rustv2 emit-module core/random_native.rv -o build/random_native-stage2.rs
	cmp build/random_native.rs build/random_native-stage2.rs
	build/rustv2 emit-module core/seq.rv -o build/seq-stage2.rs
	cmp build/seq.rs build/seq-stage2.rs
	build/rustv2 emit-module core/docopt.rv -o build/docopt-stage2.rs
	cmp build/docopt.rs build/docopt-stage2.rs
	build/rustv2 emit-module core/cli.rv $(CLI_HELPERS) -o build/cli-stage2.rs
	cmp build/cli.rs build/cli-stage2.rs
	build/rustv2 emit-module core/math.rv core/math_text.rv -o build/math-stage2.rs
	cmp build/math.rs build/math-stage2.rs
	build/rustv2 emit-module core/test.rv -o build/test-stage2.rs
	cmp build/test.rs build/test-stage2.rs
	build/rustv2 emit-module core/grid.rv -o build/grid-stage2.rs
	cmp build/grid.rs build/grid-stage2.rs
	build/rustv2 emit-module core/collections.rv -o build/collections-stage2.rs
	cmp build/collections.rs build/collections-stage2.rs
	build/rustv2 emit-module core/history.rv -o build/history-stage2.rs
	cmp build/history.rs build/history-stage2.rs
	build/rustv2 emit-module core/music.rv core/notes.rv -o build/music-stage2.rs
	cmp build/music.rs build/music-stage2.rs
	build/rustv2 emit-module core/geo.rv -o build/geo-stage2.rs
	cmp build/geo.rs build/geo-stage2.rs
	build/rustv2 emit-module core/pcm.rv -o build/pcm-stage2.rs
	cmp build/pcm.rs build/pcm-stage2.rs
	build/rustv2 emit-module core/resample.rv -o build/resample-stage2.rs
	cmp build/resample.rs build/resample-stage2.rs
	python3 tests/aliases.py
	python3 tests/local_modules.py
	python3 tests/lsp.py --catalog
	python3 tests/import_paths.py
	python3 tests/type_parser.py
	python3 tests/tuples.py
	python3 tests/type_aliases.py
	python3 tests/type_arguments.py
	python3 tests/named_arguments.py
	python3 tests/default_arguments.py
	python3 tests/methods.py
	python3 tests/receiver_types.py
	python3 tests/method_checks.py
	python3 tests/associated.py
	python3 tests/traits.py
	python3 tests/where_clauses.py
	python3 tests/generic_traits.py
	python3 tests/associated_types.py
	python3 tests/trait_defaults.py
	python3 tests/supertraits.py
	python3 tests/user_iteration.py
	python3 tests/function_values.py
	python3 tests/closure_types.py
	python3 tests/library_functions.py
	python3 tests/library_catalog.py
	python3 tests/signatures.py
	python3 tests/symbols.py
	python3 tests/staged_build.py
	python3 tests/frontend_benchmark.py
	python3 tests/frontend_profile.py
	python3 tests/source_compatibility.py
	python3 tests/reproducible.py
	python3 tests/incremental.py
	python3 tests/value_calls.py
	python3 tests/direct_calls.py
	python3 tests/invocations.py
	python3 tests/native_measurements.py
	python3 tests/borrowed_reads.py
	python3 tests/value_transfers.py
	python3 tests/buffer_reads.py
	python3 tests/text_loop_reads.py
	python3 tests/indexed_reads.py
	python3 tests/declarations.py
	python3 tests/binary_expressions.py
	python3 tests/operator_order.py
	python3 tests/instructions.py
	python3 tests/folding.py
	python3 tests/bit_updates.py
	python3 tests/widths.py
	python3 tests/arrays.py
	python3 tests/const_lengths.py
	python3 tests/syntax.py
	python3 tests/generic_bounds.py
	python3 tests/spelling.py
	python3 tests/generic_bodies.py
	python3 tests/numeric_bounds.py
	python3 tests/type_requirements.py
	python3 tests/obligations.py
	python3 tests/fast_check.py
	python3 tests/capabilities.py
	python3 tests/sdk_signatures.py
	python3 tests/stdlib_sources.py
	python3 tests/type_report.py
	python3 tests/source_diagnostics.py
	python3 tests/recovery.py
	python3 tests/compiler_fuzz.py --native
	python3 tests/compiler_fuzz.py --native --declarations
	python3 tests/compiler_fuzz.py --native --floats
	python3 tests/compiler_fuzz.py --native --records
	python3 tests/compiler_fuzz.py --native --arguments
	python3 tests/compiler_fuzz.py --native --fields
	python3 tests/compiler_fuzz.py --native --shapes
	python3 tests/compiler_fuzz.py --native --constructors
	python3 tests/compiler_fuzz.py --native --calls
	python3 tests/standard_records.py
	python3 tests/library_types.py
	python3 tests/standard_calls.py
	python3 tests/standard_labels.py
	python3 tests/edit_sessions.py
	python3 tests/literals.py
	python3 tests/constants.py
	python3 tests/interpolation.py
	python3 tests/format_fields.py
	python3 tests/patterns.py
	python3 tests/private_fields.py
	python3 tests/pattern_coverage.py
	python3 tools/standard_signatures.py
	rustc --edition=2021 --test tests/catalog_index.rs -o build/test-catalog-index
	build/test-catalog-index
	python3 tests/inference.py
	python3 tests/inference_holes.py
	python3 tests/inference_graphs.py
	python3 tests/comparisons.py
	python3 tests/control_paths.py
	python3 tests/defer.py
	python3 tests/layouts.py
	python3 tests/boxed_values.py
	python3 tests/synchronous.py
	python3 tests/shared_sync.py
	python3 tests/inline_modules.py
	python3 tests/host_functions.py
	python3 tests/native_library.py
	python3 tests/assets.py build/rustv2
	build/rustv2 emit-sync --slices $(SDL_KERNELS) -o build/sdl_slices-stage2.rs
	cmp build/sdl_slices.rs build/sdl_slices-stage2.rs
	build/rustv2 emit-sync --slices core/sound.rv core/notes.rv -o build/sound-stage2.rs
	cmp build/sound.rs build/sound-stage2.rs
	build/rustv2 emit-sync --slices core/light_pass.rv -o build/light_pass-stage2.rs
	cmp build/light_pass.rs build/light_pass-stage2.rs
	rustc --edition=2021 --test tests/light_pass.rs -o build/test-light-pass
	build/test-light-pass
	build/rustv2 emit-module core/time.rv $(TIME_SOURCES) -o build/time-stage2.rs
	cmp build/time.rs build/time-stage2.rs
	build/rustv2 emit-sync $(UTC_SOURCES) -o build/file_time-stage2.rs
	cmp build/file_time.rs build/file_time-stage2.rs
	build/rustv2 emit-sync core/file_identity.rv -o build/file_identity-stage2.rs
	cmp build/file_identity.rs build/file_identity-stage2.rs
	build/rustv2 emit-sync core/tree_walk.rv -o build/tree_walk-stage2.rs
	cmp build/tree_walk.rs build/tree_walk-stage2.rs
	python3 tests/calendar_time.py
	python3 tests/glob_paths.py
	python3 tests/windows_arguments.py
	build/rustv2 emit-sync $(HTTP_POLICY) -o build/http_policy-stage2.rs
	cmp build/http_policy.rs build/http_policy-stage2.rs
	build/rustv2 emit-module core/http.rv core/http_store.rv -o build/http-stage2.rs
	cmp build/http.rs build/http-stage2.rs
	build/rustv2 emit-module core/http_client.rv -o build/http_client-stage2.rs
	cmp build/http_client.rs build/http_client-stage2.rs
	python3 tests/http_retry.py
	build/rustv2 emit-sync $(BYTE_SOURCES) -o build/bytes-stage2.rs
	cmp build/bytes.rs build/bytes-stage2.rs
	RUSTV_CORE_DIR="$(abspath build)" rustc --edition=2021 -O --test tests/byte_search.rs -o build/test-byte-search
	build/test-byte-search
	build/rustv2 emit-sync --slices core/checksum.rv -o build/checksum-stage2.rs
	cmp build/checksum.rs build/checksum-stage2.rs
	build/rustv2 emit-sync --inline $(HASH_SOURCES) -o build/hash-stage2.rs
	cmp build/hash.rs build/hash-stage2.rs
	build/rustv2 emit-sync --slices $(COMPRESSION_SOURCES) -o build/compression-stage2.rs
	cmp build/compression.rs build/compression-stage2.rs
	python3 tests/compression.py
	build/rustv2 emit-sync --slices $(ZSTD_SOURCES) -o build/zstandard-stage2.rs
	cmp build/zstandard.rs build/zstandard-stage2.rs
	python3 tests/zstandard.py
	build/rustv2 emit-sync --slices core/snappy.rv -o build/snappy-stage2.rs
	cmp build/snappy.rs build/snappy-stage2.rs
	RUSTV_CORE_DIR="$(abspath build)" rustc --edition=2021 -O -C overflow-checks=yes --test tests/snappy.rs -o build/test-snappy
	build/test-snappy
	build/rustv2 emit-sync $(ZIP_SOURCES) -o build/zip_writer-stage2.rs
	cmp build/zip_writer.rs build/zip_writer-stage2.rs
	build/rustv2 emit-sync $(LIBRARY_ARCHIVE_SOURCES) -o build/library_archive-stage2.rs
	cmp build/library_archive.rs build/library_archive-stage2.rs
	build/rustv2 emit-sync $(DIGEST_SOURCES) -o build/digests-stage2.rs
	cmp build/digests.rs build/digests-stage2.rs
	RUSTV_CORE_DIR="$(abspath build)" rustc --edition=2021 --cfg rv_scanner --test tests/digest_driver.rs -o build/test-digest-driver
	build/test-digest-driver
	build/rustv2 emit-sync --export-runtime core/native_core.rv -o build/native_core-stage2.rs
	cmp build/native_core.rs build/native_core-stage2.rs
	build/rustv2 emit-sync --use-runtime crate::native_core::rustv $(STATS_COLUMNS) -o build/stats_columns-stage2.rs
	cmp build/stats_columns.rs build/stats_columns-stage2.rs
	build/rustv2 emit-sync core/audio.rv -o build/audio-stage2.rs
	cmp build/audio.rs build/audio-stage2.rs
	build/rustv2 emit-sync $(COLOR_SOURCES) -o build/color-stage2.rs
	cmp build/color.rs build/color-stage2.rs
	build/rustv2 emit-module core/csv_file.rv -o build/csv_file-stage2.rs
	cmp build/csv_file.rs build/csv_file-stage2.rs
	build/rustv2 emit-module core/fs.rv -o build/fs-stage2.rs
	cmp build/fs.rs build/fs-stage2.rs
	build/rustv2 emit-module core/fs_stream.rv -o build/fs_stream-stage2.rs
	cmp build/fs_stream.rs build/fs_stream-stage2.rs
	build/rustv2 emit-sync --inline $(CSV_SOURCES) -o build/csv-stage2.rs
	cmp build/csv.rs build/csv-stage2.rs
	build/rustv2 emit-module core/regex.rv -o build/regex-stage2.rs
	cmp build/regex.rs build/regex-stage2.rs
	build/rustv2 emit-sync --inline $(REGEX_TEMPLATE_SOURCES) -o build/regex_template-stage2.rs
	cmp build/regex_template.rs build/regex_template-stage2.rs
	build/rustv2 emit-sync --inline $(QR_SOURCES) -o build/qr-stage2.rs
	cmp build/qr.rs build/qr-stage2.rs
	build/rustv2 emit-sync --inline $(RASTER_SOURCES) -o build/raster-stage2.rs
	cmp build/raster.rs build/raster-stage2.rs
	build/rustv2 emit-sync --use-runtime crate::native_core::rustv $(GLOB_WALK_SOURCES) -o build/glob_walk-stage2.rs
	cmp build/glob_walk.rs build/glob_walk-stage2.rs
	@set -eu; for module in $(basename $(notdir $(NATIVE_CORE))); do \
	    build/rustv2 emit-sync --use-runtime crate::native_core::rustv core/$$module.rv -o build/$$module-stage2.rs; \
	    cmp build/$$module.rs build/$$module-stage2.rs; \
	done
	python3 tests/launch.py
	python3 tests/projects.py
	python3 tests/package_namespaces.py
	python3 tests/library_archive.py
	python3 tests/station_project.py
	python3 tests/workspaces.py
	python3 tests/locks.py
	python3 tests/format.py
	python3 tests/test_runner.py
	python3 tests/test_cases.py
	python3 tests/test_coverage.py
	python3 tests/benchmark.py
	python3 tests/inspection.py
	python3 tests/project_docs.py
	python3 tests/api_diff.py
	python3 tests/application_images.py
	python3 tests/application_bundle.py
	python3 tests/console.py
	python3 tests/lantern_tests.py
	build/rustv1 test tests/lantern_menu.rv
	python3 tests/sdk_commands.py
	python3 tests/runtime_inputs.py
	python3 tests/runtime_selection.py
	python3 tests/sdk_package_list.py
	python3 tests/installer_download.py
	python3 tests/release_archives.py
	python3 tests/watch.py
	python3 tests/records.py
	python3 tests/diagnostics.py
	build/rustv1 build ports/geometry.rv -o build/geometry
	build/geometry
	build/rustv2 build examples/word_count.rv -o build/stage2-word-count
	build/stage2-word-count "pear apple pear" > build/stage2.actual
	printf 'apple,1\npear,2\n' | cmp - build/stage2.actual

.PHONY: check-contracts test-lab
build/contracts/test-lab: $(wildcard tools/test_lab/*.rv) build/rustv1 build/sdk.version
	mkdir -p build/contracts
	build/rustv1 build tools/test_lab/*.rv -o $@

test-lab: compiler build/rustv2 build/contracts/test-lab
	build/contracts/test-lab

check-contracts: compiler build/rustv2 build/contracts/test-lab
	rustc --edition=2021 --test bootstrap/compiler.rs -o build/contracts/compiler-seed
	build/contracts/compiler-seed
	python3 tests/contract_runner.py
	python3 tests/test_lab.py
	@set -eu; work=$$(mktemp -d build/contracts/.check-XXXXXXXX); \
	trap 'rm -f "$$work/result.json"; rmdir "$$work"' EXIT; \
	status=0; python3 tools/contracts.py --stage 2 --strict --timeout 420 $(CONTRACT_FLAGS) --report "$$work/result.json" || status=$$?; \
	if test -s "$$work/result.json"; then build/contracts/test-lab --export "$$work/result.json"; fi; \
	exit "$$status"

.PHONY: check-language
check-language: compiler build/rustv2
	python3 tests/language_guide.py
	sh tests/control_flow.sh
	python3 tests/target_parity.py
	python3 tests/index_writes.py
	python3 tests/collection_literals.py

.PHONY: check-system
check-system: compiler build/librustv_sys.rlib
	python3 tests/system.py
	rustc --edition=2021 --test tests/probes.rs --extern rustv_sys=build/librustv_sys.rlib -o build/test-probes
	build/test-probes

.PHONY: check check-examples
check: check-bootstrap check-language check-contracts check-examples check-standard check-interop check-ports
ifeq ($(shell uname -s),Linux)
check: check-system
endif

check-examples: compiler
	build/rustv1 run examples/sensor_peaks.rv > build/sensor-peaks.actual
	printf 'freezer -14 above limit\nhumidity 45 within limit\n' | cmp - build/sensor-peaks.actual
	build/rustv1 build examples/station_report.rv -o build/station-report
	build/station-report > build/station-report.actual
	printf 'lake 1\npine 2\nhill missing\n' | cmp - build/station-report.actual
	build/rustv1 build tests/images.rv -o build/test-images
	build/test-images
	build/rustv1 build examples/movement.rv -o build/movement
	build/movement > build/movement.actual
	printf '3.0\n2.0\n' | cmp - build/movement.actual
	build/rustv1 build examples/word_count.rv -o build/word_count
	build/word_count "pear apple pear" > build/word-count.actual
	printf 'apple,1\npear,2\n' | cmp - build/word-count.actual
	build/word_count "роза　pear  роза" > build/word-count.actual
	printf 'pear,1\nроза,2\n' | cmp - build/word-count.actual
	build/word_count "ro,jo　Apple ro,jo" > build/word-count.actual
	printf 'Apple,1\n"ro,jo",2\n' | cmp - build/word-count.actual
	build/rustv1 build examples/tasks.rv -o build/tasks
	build/tasks

.PHONY: check-standard check-interop
check-standard: compiler build/rustv0 build/rustv2
	python3 tests/seeded.py
	@set -eu; for stage in 0 1; do \
		build/rustv$$stage build tests/report_values.rv -o build/test-report-values; \
		build/test-report-values; \
		build/rustv$$stage build tests/url_scope.rv -o build/test-url-scope; \
		build/test-url-scope; \
		build/rustv$$stage build tests/parquet_browser.rv -o build/test-parquet-browser; \
		build/test-parquet-browser; \
		build/rustv$$stage build tests/geo.rv -o build/test-geo; \
		build/test-geo; \
		build/rustv$$stage build tests/pcm.rv -o build/test-pcm; \
		build/test-pcm; \
		build/rustv$$stage build tests/resample.rv -o build/test-resample; \
		build/test-resample; \
		build/rustv$$stage build tests/outcomes.rv -o build/test-outcomes; \
		build/test-outcomes > build/outcomes.actual; \
		printf 'fallback\noutcomes\n' | cmp - build/outcomes.actual; \
		build/rustv$$stage build tests/editing.rv -o build/test-editing; \
		build/test-editing; \
		build/rustv$$stage build tests/grid.rv -o build/test-grid; \
		build/test-grid > build/grid.actual; \
		printf '6 cells, 3 islands\n' | cmp - build/grid.actual; \
		build/rustv$$stage build tests/history.rv -o build/test-history; \
		build/test-history > build/history.actual; \
		printf 'two 16\n' | cmp - build/history.actual; \
		build/rustv$$stage build tests/music.rv -o build/test-music; \
		build/test-music > build/music.actual; \
		printf 'G4+B4 ~ | . ~ F4\n' | cmp - build/music.actual; \
		build/rustv$$stage build tests/tween.rv -o build/test-tween; \
		build/test-tween > build/tween.actual; \
		printf 'curves\n' | cmp - build/tween.actual; \
		build/rustv$$stage build tests/seq.rv -o build/test-seq; \
		build/rustv$$stage build tests/callbacks.rv -o build/test-callbacks; \
		build/test-callbacks > build/callbacks.actual; \
		printf 'Table 1 SKY, Table 2 PIP\n' | cmp - build/callbacks.actual; \
		build/test-seq > build/seq.actual; \
		printf '1\n2\n3\n1\n2\n3\n1\n2\n1\n2\n1\n2\n1\n' | cmp - build/seq.actual; \
		build/rustv$$stage build tests/seq_async.rv -o build/test-seq-async; \
		build/test-seq-async > build/seq-async.actual; \
		printf '1\n2\n3\ndone\n' | cmp - build/seq-async.actual; \
	done
	build/rustv1 build tests/sdl.rv -o build/test-sdl
	build/test-sdl
	build/rustv1 build tests/sdl_streams.rv -o build/test-streams
	build/test-streams
	build/rustv1 build tests/sdl_time.rv -o build/test-sdl-time
	build/test-sdl-time
	rustc --edition=2021 --test tests/mesh.rs -o build/test-mesh
	build/test-mesh
	rustc --edition=2021 --test tests/stamp.rs $(STD_FLAGS) --extern rustv_modules=build/librustv_modules.rlib -o build/test-stamp
	build/test-stamp
	RUSTV_CORE_DIR="$(abspath build)" rustc --edition=2021 --test tests/watch_events.rs $(STD_FLAGS) \
	    --extern rustv_modules=build/librustv_modules.rlib \
	    --extern tokio=build/$$(grep '^stdlib-deps/libtokio-' build/sdk-deps.list) -o build/test-watch-events
	build/test-watch-events
	python3 tests/lantern_package.py
	python3 tests/generated_sources.py
	python3 tests/vendor_sources.py
	python3 tests/standard.py
	python3 tests/audio.py
	python3 tests/queue_values.py
	python3 tests/queue_storage.py
	python3 tests/ordered_collections.py
	python3 tests/rings.py
	python3 tests/hash_tables.py
	python3 tests/algorithms.py
	python3 tests/hash_keys.py
	python3 tests/ordered_types.py
	python3 tests/graph.py
	python3 tests/graph_analysis.py
	python3 tests/ranges.py
	python3 tests/binary.py
	python3 tests/binary_layouts.py
	python3 tests/integer_math.py
	python3 tests/decimal_text.py
	python3 tests/iter.py
	python3 tests/iter_pipelines.py
	python3 tests/validation.py
	python3 tests/matrix.py
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/tensor.rv tests/contracts/stdlib/tensor_quantized.rv tests/contracts/stdlib/spatial.rv tests/contracts/stdlib/neural.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/autodiff.rv tests/contracts/stdlib/recurrent.rv tests/contracts/stdlib/safetensors.rv tests/contracts/stdlib/tokenizer.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/transformer.rv
	build/rustv1 check --fast examples/ai/ink.rv examples/ai/learn_ink.rv
	build/rustv1 test examples/ai/ink.rv examples/ai/ink_test.rv
	build/rustv1 check --fast examples/ai/loupe.rv examples/ai/loupe_samples.rv examples/ai/learn_loupe.rv
	build/rustv1 check --fast examples/ai/loupe.rv examples/ai/enlarge.rv
	build/rustv1 test examples/ai/loupe.rv examples/ai/loupe_samples.rv examples/ai/loupe_test.rv
	build/rustv1 test examples/ai/tokens.rv
	build/rustv1 check --fast examples/ai/flags.rv examples/ai/flag_samples.rv examples/ai/learn_flags.rv
	build/rustv1 check --fast examples/ai/flags.rv examples/ai/ask_flags.rv
	build/rustv1 check --fast examples/ai/flags.rv examples/ai/flag_samples.rv examples/ai/compact_flags.rv
	build/rustv1 test examples/ai/flags.rv examples/ai/flag_samples.rv examples/ai/flags_test.rv
	build/rustv1 check --fast examples/ai/ribbons.rv examples/ai/ribbon_samples.rv examples/ai/learn_ribbons.rv
	build/rustv1 test examples/ai/ribbons.rv examples/ai/ribbon_samples.rv examples/ai/ribbons_test.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/navigation.rv tests/contracts/stdlib/layout.rv tests/contracts/stdlib/forms.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/strokes.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/psf.rv
	python3 tests/psf.py
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/tar.rv
	python3 tests/tar.py
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/multiboot.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/devicetree.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/calendar.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/cron.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/case.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/sketch.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/diff.rv
	python3 tests/merge3.py
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/humanize.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/fuzzy.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/semver.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/cbor.rv
	python3 tests/cbor.py
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/crc.rv
	python3 tests/crc.py
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/bigdecimal.rv
	python3 tests/bigdecimal.py
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/packet.rv
	python3 tests/packet.py
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/atlas.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/vision.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/plot.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/dsp.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/ui.rv tests/contracts/stdlib/datagrid.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/devices.rv tests/contracts/stdlib/wire.rv tests/contracts/stdlib/modbus.rv tests/contracts/stdlib/mqtt.rv tests/contracts/stdlib/sensors.rv tests/contracts/stdlib/sensor_trace.rv
	build/rustv1 check --fast examples/iot/climate_log.rv
	build/rustv1 test examples/iot/trace_report.rv
	build/rustv1 test examples/iot/panel_meter.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/source.rv tests/contracts/stdlib/firmware.rv tests/contracts/stdlib/arduino.rv
	build/rustv1 check --fast --lib examples/arduino/light_probe.rv
	build/rustv1 check --fast --lib examples/arduino/trace.rv
	build/rustv1 check --fast --lib examples/arduino/meter.rv
	build/rustv1 check --fast --lib examples/arduino/register_bank.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/buffer.rv tests/contracts/stdlib/elf.rv tests/contracts/stdlib/pe.rv tests/contracts/stdlib/uefi.rv tests/contracts/stdlib/disk.rv tests/contracts/stdlib/fat.rv tests/contracts/stdlib/initrd.rv tests/contracts/stdlib/packed.rv
	python3 tests/elf_symbols.py
	build/rustv1 check --fast examples/os/compile.rv
	build/rustv1 check --fast examples/os/inspect.rv
	python3 tests/numeric.py
	python3 tests/stream_traits.py
	python3 tests/stats_numeric.py
	python3 tests/stats_windows.py
	python3 tests/outcomes.py
	python3 tests/structured_errors.py
	python3 tests/detailed_errors.py
	python3 tests/json_stream.py
	python3 tests/csv_typed.py
	python3 tests/schema_migration.py
	python3 tests/text_storage.py
	python3 tests/unicode.py
	python3 tests/frequency.py
	python3 tests/raster_filters.py
	python3 tests/storage.py
	python3 tests/scene_motion.py
	python3 tests/desktop_actions.py
	python3 tests/task_channels.py
	python3 tests/task_deadlines.py
	python3 tests/runtime_sites.py
	python3 tests/parallel.py
	rustc --edition=2021 --test tests/task_pool.rs $(STD_FLAGS) --extern rustv_modules=build/librustv_modules.rlib \
	    --extern tokio=build/$$(grep '^stdlib-deps/libtokio-' build/sdk-deps.list) -o build/test-task-pool
	build/test-task-pool
	python3 tests/sqlite_snapshot.py build/rustv0 build/rustv1
	python3 tests/sqlite_store.py build/rustv0 build/rustv1
	python3 tests/local_http.py build/rustv0 build/rustv1
	RUSTV_CORE_DIR="$(abspath build)" cargo test --locked --offline --config build/vendor.toml --manifest-path stdlib/Cargo.toml --target-dir build/cargo -p clock_metrics -p directory_reader -p directory_tree -p file_metadata -p host_metrics -p volume_metrics -p pressure_metrics -p windows_metrics -p rustv_temp -p temp_space
	@set -e; for stage in 0 1 2; do \
		build/rustv$$stage build --sdk-only tests/clock_metrics.rv -o build/test-clock-metrics; \
		build/test-clock-metrics; \
		build/rustv$$stage build --sdk-only tests/directory_reader.rv -o build/test-directory-reader; \
		build/test-directory-reader; \
		build/rustv$$stage build --sdk-only tests/directory_tree.rv -o build/test-directory-tree; \
		build/test-directory-tree; \
		build/rustv$$stage build --sdk-only tests/file_metadata.rv -o build/test-file-metadata; \
		build/test-file-metadata; \
		build/rustv$$stage build --sdk-only tests/host_metrics.rv -o build/test-host-metrics; \
		build/test-host-metrics; \
		build/rustv$$stage build --sdk-only tests/volume_metrics.rv -o build/test-volume-metrics; \
		build/test-volume-metrics; \
		build/rustv$$stage build --sdk-only tests/pressure_metrics.rv -o build/test-pressure-metrics; \
		build/test-pressure-metrics; \
		build/rustv$$stage build --sdk-only tests/windows_metrics.rv -o build/test-windows-metrics; \
		build/test-windows-metrics; \
		build/rustv$$stage build --sdk-only tests/temp_space.rv -o build/test-temp-space; \
		build/test-temp-space; \
		build/rustv$$stage build --sdk-only tests/gzip.rv -o build/test-gzip; \
		build/test-gzip; \
	done
	python3 tests/sdk_cli.py
	python3 tests/module_targets.py
	python3 tests/synchronous_ip.py
	python3 tests/synchronous_tracing.py
	python3 tests/synchronous_utf16.py
	python3 tests/encoding_core.py
	python3 tests/checksums.py
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/webapp.rv tests/contracts/stdlib/html.rv tests/contracts/stdlib/multipart.rv tests/contracts/stdlib/sse.rv tests/contracts/stdlib/http.rv
	build/rustv1 test tests/contracts/support.rv tests/contracts/stdlib/http_stream.rv tests/contracts/stdlib/http_content.rv tests/contracts/stdlib/http_tus.rv tests/contracts/stdlib/http_store.rv
	build/rustv1 check examples/web/fieldbook.rv
	build/rustv1 check examples/web/relay.rv
	build/rustv1 check examples/web/observe.rv
	build/rustv1 check examples/web/download.rv
	build/rustv1 test examples/web/receive.rv
	build/rustv1 test examples/web/parcel.rv
	build/rustv1 test examples/web/waypoint.rv
	build/rustv1 test examples/web/carry.rv
	build/rustv1 test examples/web/listening_room.rv
	build/rustv1 test examples/web/cutline.rv
	python3 tests/http_server.py
	python3 tests/http_client.py
	python3 tests/streams.py
	python3 tests/file_streams.py
	python3 tests/io_scopes.py
	python3 tests/file_ops.py
	python3 tests/net.py
	python3 tests/crypto.py
	python3 tests/vault_files.py build/rustv2
	python3 tests/service_schedule.py build/rustv2
	python3 tests/digests.py
	python3 tests/data.py
	python3 tests/xml_stream.py
	python3 tests/csv_index.py
	python3 tests/csv_tabs.py
	python3 tests/wav_codec.py
	python3 tests/wav_read.py
	python3 tests/color_core.py
	python3 tests/terminal.py
	python3 tests/terminal_colors.py
	python3 tests/terminal_detection.py
	python3 tests/qr.py
	build/rustv0 build tests/color.rv -o build/test-color-seed
	build/test-color-seed
	build/rustv1 build tests/color.rv -o build/test-color
	build/test-color
	python3 tests/ulid.py
	python3 tests/object_id.py
	python3 tests/cuid.py
	python3 tests/uuid_values.py
	build/rustv1 build core/uuid_clock.rv tests/uuid_clock.rv -o build/test-uuid-clock
	timeout 20 build/test-uuid-clock
	build/rustv1 build core/ids.rv tests/ulid_step.rv -o build/test-ulid
	timeout 20 build/test-ulid
	build/rustv1 build core/ids.rv tests/nanoid.rv -o build/test-nanoid
	timeout 20 build/test-nanoid
	build/rustv0 build tests/identifiers.rv -o build/test-ids-seed
	timeout 20 build/test-ids-seed
	build/rustv1 build tests/identifiers.rv -o build/test-ids
	timeout 20 build/test-ids
	python3 tests/toml_queries.py
	build/rustv1 build examples/toml_query.rv -o build/toml-query
	build/toml-query > build/toml-query.actual
	printf 'demo\n# settings\n[app]\nname = "Lantern" # shown in the window\n' | cmp - build/toml-query.actual
	build/rustv1 build examples/byte_view.rv -o build/byte-view
	printf 'xRV\377' | NO_COLOR=1 build/byte-view -s1 -c3 > build/byte-view.actual
	printf '00000001 52 56 FF\n' | cmp - build/byte-view.actual
	printf 'xRV\377' | NO_COLOR=1 build/byte-view --offset 1 --length 256 > build/byte-view.actual
	printf '00000001 52 56 FF\n' | cmp - build/byte-view.actual
	@for option in --length=0 --bytes=257; do \
	    NO_COLOR=1 build/byte-view "$$option" build/missing-input 2> build/byte-view.err && exit 1; \
	    test $$? -eq 2 && grep -Fq '1..=256' build/byte-view.err || exit 1; \
	done
	build/rustv1 build examples/replace.rv -o build/replace
	printf 'draft draft\ndraft' | build/replace > build/replace.actual
	printf 'ready draft\nready' | cmp - build/replace.actual
	build/rustv1 build examples/music_catalog.rv -o build/music_catalog
	build/music_catalog > build/music_catalog.actual
	printf '"Cello, live",https://example.org/music/cello.wav\n' | cmp - build/music_catalog.actual

check-interop: compiler
	python3 tests/native_pack_python.py build
	python3 tests/native_project.py build/rustv1
	python3 tests/native_test.py build
	python3 tests/native_pack.py build
	python3 tests/native_libraries.py build
	python3 tests/native_pack_verification.py build
	python3 tests/native_library_copies.py build
	python3 tests/sdk_only.py build/rustv0 build/rustv1
	python3 tests/native_compact.py build
	python3 tests/rust_import.py build/rustv-import build/rustv1
	python3 tests/rust_import_numeric.py build/rustv-import build/rustv1
	python3 tests/rust_import_paths.py build/rustv-import build/rustv1
	python3 tests/rust_import_control.py build/rustv-import build/rustv1
	python3 tests/rust_import_records.py build/rustv-import build/rustv1
	python3 tests/rust_import_bytes.py build/rustv-import build/rustv1
	build/rustv1 check examples/rust_url/main.rv
	build/rustv1 build examples/rust_url/main.rv -o build/rust_url
	build/rust_url > build/rust_url.actual
	printf 'example.org\n' | cmp - build/rust_url.actual

.PHONY: check-ports
check-ports: compiler
	build/rustv1 build ports/spotify_titles.rv -o build/spotify_titles
	printf 'artist,Track Name\r\nname," a,b "\r\nshort\r\nname,雪,extra\r\n' > build/playlist.csv
	build/spotify_titles build/playlist.csv > build/playlist.actual
	printf '"a,b"\n雪\n' | cmp - build/playlist.actual
	build/rustv1 build examples/wav_inventory.rv -o build/wav_inventory

GITBOX_SOURCES := $(wildcard ports/gitbox/*.rv)
.PHONY: gitbox check-gitbox
gitbox: build/gitbox build/gitbox-gtk
build/gitbox-gtk: $(wildcard ports/gitbox/gui/*.rv) ports/gitbox/desktop_shared.rv build/rustv1 build/sdk.version
	build/rustv1 build $(wildcard ports/gitbox/gui/*.rv) ports/gitbox/desktop_shared.rv -o $@
build/gitbox: $(GITBOX_SOURCES) build/rustv1 build/sdk.version
	build/rustv1 build $(GITBOX_SOURCES) -o $@

GITBOX_EXPORT_SOURCES := $(addprefix ports/gitbox/,archive.rv archive_policy.rv dataset.rv document_failure.rv imported_export.rv research.rv training_text.rv filtered_receipt.rv)
build/gitbox-research-export: ports/gitbox/examples/research_export.rv $(GITBOX_EXPORT_SOURCES) build/rustv1 build/sdk.version
	build/rustv1 build $< $(GITBOX_EXPORT_SOURCES) -o $@

check-gitbox: gitbox build/gitbox-research-export
	python3 tests/archive_writer.py
	python3 tests/git_fetch_update.py build/rustv1
	python3 tests/gitbox_export_api.py build/gitbox-research-export
	python3 tests/gitbox.py build/gitbox
	python3 tests/gitbox_cli.py build/gitbox
	python3 tests/gitbox_pagination.py build/gitbox
	python3 tests/gitbox_admin.py build/gitbox
	python3 tests/gitbox_discovery.py build/gitbox
	python3 tests/gitbox_metadata.py build/gitbox
	python3 tests/gitbox_dataset.py build/gitbox
	python3 tests/gitbox_binary.py build/gitbox
	python3 tests/gitbox_receipts.py build/gitbox
	python3 tests/gitbox_retirement.py build/gitbox
	python3 tests/gitbox_prune.py build/gitbox
	python3 tests/gitbox_shard_recovery.py build/gitbox
	python3 tests/gitbox_head_probe.py build/gitbox
	python3 tests/gitbox_resume.py build/gitbox
	python3 tests/gitbox_sync.py build/gitbox

MCP_TESTS := $(sort $(wildcard tests/gitbox_mcp_*.py))
.PHONY: check-gitbox-mcp
check-gitbox-mcp: gitbox $(if $(RUSTV_SDK),,build/rustv-linux-full-sdk.tar.gz)
	@set -eu; sdk="$${RUSTV_SDK:-}"; \
	if [ -z "$$sdk" ]; then \
	    sdk=$$(mktemp -d); trap 'rm -rf "$$sdk"' EXIT; \
	    tar -xzf build/rustv-linux-full-sdk.tar.gz -C "$$sdk" engines; \
	fi; \
	for suite in $(MCP_TESTS); do RUSTV_SDK="$$sdk" python3 "$$suite" build/gitbox; done

check: check-gitbox check-gitbox-mcp

GITBOX_REFERENCE_CHECKOUT ?= build/gitbox-validation/main-ff387de
GITBOX_REFERENCE_CLI ?= $(GITBOX_REFERENCE_CHECKOUT)/target/debug/gitbox
GITBOX_PARITY_CLI ?= build/gitbox
GITBOX_PARITY_REQUIRE ?= all
GITBOX_PARITY_PORT ?= 41837
.PHONY: check-gitbox-parity
ifeq ($(GITBOX_PARITY_CLI),build/gitbox)
check-gitbox-parity: build/gitbox
endif
check-gitbox-parity:
	@test -x "$(GITBOX_REFERENCE_CLI)" || { echo "Set GITBOX_REFERENCE_CLI to the reference executable" >&2; exit 1; }
	@test -x "$(GITBOX_PARITY_CLI)" || { echo "Missing RustV executable: $(GITBOX_PARITY_CLI)" >&2; exit 1; }
	@mkdir -p build/gitbox-validation
	@if [ "$(GITBOX_PARITY_REQUIRE)" != "executable" ]; then \
	    GITBOX_REFERENCE_CLI="$(GITBOX_REFERENCE_CLI)" python3 tests/gitbox_cli.py "$(GITBOX_PARITY_CLI)" build/gitbox-validation/help-comparison.json && \
	    GITBOX_REFERENCE_CLI="$(GITBOX_REFERENCE_CLI)" python3 tests/gitbox_pagination.py "$(GITBOX_PARITY_CLI)" && \
	    GITBOX_REFERENCE_CLI="$(GITBOX_REFERENCE_CLI)" python3 tests/gitbox_head_probe.py "$(GITBOX_PARITY_CLI)" && \
	    GITBOX_REFERENCE_CLI="$(GITBOX_REFERENCE_CLI)" python3 tests/gitbox_prune.py "$(GITBOX_PARITY_CLI)" && \
	    GITBOX_REFERENCE_CLI="$(GITBOX_REFERENCE_CLI)" python3 tests/gitbox_receipts.py "$(GITBOX_PARITY_CLI)" && \
	    GITBOX_REFERENCE_CLI="$(GITBOX_REFERENCE_CLI)" python3 tests/gitbox_retirement.py "$(GITBOX_PARITY_CLI)" && \
	    GITBOX_REFERENCE_CLI="$(GITBOX_REFERENCE_CLI)" python3 tests/gitbox_shard_recovery.py "$(GITBOX_PARITY_CLI)" && \
	    GITBOX_REFERENCE_CLI="$(GITBOX_REFERENCE_CLI)" python3 tests/gitbox_resume.py "$(GITBOX_PARITY_CLI)"; \
	fi
	@status=0; for scenario in fresh reuse migration compressed sharded sharded-reuse sharded-migration research-filtered; do \
		python3 tools/gitbox_parity.py "$(GITBOX_REFERENCE_CHECKOUT)" "$(GITBOX_REFERENCE_CLI)" "$(GITBOX_PARITY_CLI)" \
		    --port "$(GITBOX_PARITY_PORT)" --scenario "$$scenario" --require "$(GITBOX_PARITY_REQUIRE)" \
		    > "build/gitbox-validation/$$scenario.json" || status=1; \
	done; exit $$status

.PHONY: sdk-linux
build/librustv_sdk.so: stdlib/sdk.rs $(addprefix build/,$(SDK_LIBS)) build/sdk-deps.list
	rustc --edition=2021 -C prefer-dynamic --crate-type=dylib --crate-name=rustv_sdk $(STD_FLAGS) \
	    --extern rustv_modules=build/librustv_modules.rlib --extern rustv_audio=build/librustv_audio.rlib \
	    --extern rustv_parquet=build/librustv_parquet.rlib --extern rustv_lantern=build/librustv_lantern.rlib $< -o $@

sdk-linux: build/rustv-linux-sdk.tar.gz

LINUX_SDK_INPUTS := VERSION LICENSE README.md $(SDK_GUIDES) $(GITBOX_PORT_FILES) $(wildcard stdlib/packages/*/*/tests.rs) tools/package_backend.py tools/lantern_package.py tools/release_sources.py tools/check_staged_sdk.py build/rustv-import build/rustv-arduino build/rustv-os build/sdk.version $(SDK_HELPERS) build/sdk-deps.list build/rustv-linux-driver build/rustv-linker build/librustv_sdk.so
build/rustv-linux-sdk.tar.gz: $(LINUX_SDK_INPUTS)
	python3 tools/package_backend.py

# A self-contained compiler and browser editor. The core-only package keeps
# its existing native build dependencies.
.PHONY: sdk-linux-playground
sdk-linux-playground: $(LINUX_SDK_INPUTS) docs
	python3 tools/package_backend.py --playground

# The ordinary compiler stays offline and needs neither native submodule.
# Restrict the default to Lantern targets so docs-only builds stay independent.
LANTERN_SOURCE = $(or $(strip $(LANTERN_ENGINE_DIR)),$(CURDIR)/stdlib/lantern)
.PHONY: compiler-lantern sdk-linux-lantern check-lantern
compiler-lantern: compiler build/sound.rs build/light_pass.rs build/lantern_api.rs native/lighting.rs native/light_pass.rs native/clips.rs native/lantern.rs native/contact_stream.rs native/gamepad.rs native/effects.rs native/sprites.rs native/typeface.rs native/widgets.rs native/polygons.rs native/replay.rs native/replay_format.rs tools/build_lantern.py tools/rustv_sdl.py tools/game_sources.py stdlib/lantern.lock stdlib/sdl.lock
	python3 tools/build_lantern.py "$(LANTERN_SOURCE)" $(LANTERN_BINDING_TESTS)

check-lantern: LANTERN_BINDING_TESTS := --test
check-lantern: compiler-lantern
	python3 tests/lantern_build.py "$(LANTERN_SOURCE)"
	python3 tests/sdl_sources.py
	python3 tests/launch.py build/lantern-local
	python3 tests/lantern.py build/lantern-local
	build/lantern-local/rustv1 test examples/lantern/tern_atlas.rv
	build/lantern-local/rustv1 test examples/ai/flags.rv examples/ai/flag_lab.rv
	build/lantern-local/rustv1 test examples/lantern/trace_scope.rv
	build/lantern-local/rustv1 test examples/lantern/reef_roll.rv
	build/lantern-local/rustv1 test examples/lantern/petal_post.rv
	build/lantern-local/rustv1 test examples/ai/ribbons.rv examples/ai/ribbon_samples.rv examples/ai/windpost.rv

sdk-linux-lantern: $(LINUX_SDK_INPUTS) check-lantern
	python3 tools/package_backend.py --lantern

# Opt-in cross compiler. Desktop-only builds need no WebAssembly sysroot.
.PHONY: compiler-lantern-web check-lantern-web sdk-linux-lantern-web
compiler-lantern-web: compiler-lantern
	python3 tools/build_lantern_web.py "$(LANTERN_SOURCE)"

check-lantern-web: check-lantern compiler-lantern-web docs
	node tests/typed_json.cjs build/lantern-local
	node tests/web_console.cjs build/lantern-local/rustv1 --compiled
	node tests/station_console.cjs build/lantern-local/rustv1
	node tests/voice_parity.cjs
	python3 tests/diagnostics.py build/lantern-local
	python3 tests/web_target.py build/lantern-local --compare-playground

sdk-linux-lantern-web: $(LINUX_SDK_INPUTS) check-lantern-web
	python3 tools/package_backend.py --lantern --web

.PHONY: sdk-linux-full
sdk-linux-full: build/rustv-linux-full-sdk.tar.gz

build/rustv-linux-full-sdk.tar.gz: build/rustv-linux-sdk.tar.gz tools/package_engines.py tools/document-engines/Dockerfile
	python3 tools/package_engines.py

.PHONY: check-sdk-linux-full
check-sdk-linux-full: sdk-linux-full
	python3 tests/package_engines.py
	python3 tests/full_sdk.py build/rustv-linux-full-sdk.tar.gz
