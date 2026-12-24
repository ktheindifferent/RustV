# RustV changelog

## Unreleased — 0.1.0-dev

### Security

- The [HTTP response reader](docs/api/http_stream.md#read-a-response) now rejects changed progress counters and flags. Pass the returned state unchanged. Resetting `received` could restore a spent body budget and setting `complete` could conceal premature EOF.
- Newly built full Linux SDKs omit the unused `pdfdetach` executable affected by CVE-2026-131842 in the 0.0.9 bundle. PDF text extraction continues to use `pdftotext`. The bundled Poppler libraries and previously published archives are unchanged. Remove both `engines/usr/bin/pdfdetach` and `engines/bin/pdfdetach` from an existing full SDK if they are not needed.

### Added

- The [expansion guide](EXPANSION-SUGGESTIONS.md) pairs open library, language and SDK projects with examples and acceptance tests.

- [Native SDL and Lantern games](docs/lantern.md#build-with-the-rustv-engine-modules) can supply a native RustV file or module directory directly to `rustv1 build --sdl-host` or `--lantern-host`. The game SDK exposes the engine, its full binary glTF importer and the SDL3 bindings together. Existing Rust hosts still work.
- [`sdl.nine_slice`](docs/api/sdl.md#sdlnine_slice) stretches a panel’s center and edges while preserving its corners and alpha in the SDK and playground.

- [Run periodic kernel jobs](docs/kernels.md#run-periodic-jobs) with `rustv-os --timer`. Extend wrapping counters, schedule absolute deadlines and count missed periods without accumulating drift. The Cadence example runs three cooperative jobs after firmware exit. [Combine deadlines with serial input and read-only ATA](docs/kernels.md#combine-input-with-a-deadline). [Split Clock](docs/kernels.md#time-laps-with-split-clock) exports lap times as CSV and compares a new run against an optional target disk.
- [Collect PCI devices](docs/kernels.md#collect-pci-devices) with `rustv-os --pci` or [uefi.with_pci](docs/api/uefi.md#include-pci-configuration-snapshots). The boot report shows device counts. [Native readers](docs/api/native.md#inspect-a-pci-inventory) decode headers, BARs, bridge windows, capability chains and MSI/MSI-X settings in borrowed snapshots.
- [Paint and animate pixels in Finch](docs/kernels.md#paint-a-sprite-in-finch). Boot a three-frame editor with mouse tools and undo history, recover the last valid serial save and exchange sprites with PNG and RVAT files.
- [Draw and export sprite sheets in a kernel](docs/api/native.md#draw-sprites-from-an-atlas). Open the same RVAT files as Lantern, look up frames by name or number, blend scaled sprites and sample their alpha without a heap.
- [Boot with a PS/2 mouse](docs/kernels.md#read-a-pc-mouse) using `rustv-os --mouse`. Receive keyboard and pointer input together with timer deadlines, COM1 traffic and disk reads.
- [Report x64 kernel faults](docs/kernels.md#stop-on-a-kernel-fault) with `rustv-os --faults` or supply a RustV display callback with `--fault-handler`. The loader captures registers on separate emergency stacks. Add [`--symbols`](docs/kernels.md#locate-a-fault-in-source) to identify emitted functions and their declaration lines. [Build tables, check gates and decode faults](docs/api/native.md#prepare-x64-exception-tables) without a heap.
- [Decode PS/2 mouse packets](docs/api/native.md#decode-a-pc-mouse) with 32 bytes per pointer. Map movement to nested canvases, follow five buttons and a scroll wheel, and cancel a drag on lost input.
- [Boot Trailhead](docs/kernels.md#boot-trailhead) to edit a packing list, time a hike and inspect PCI devices. Undo or redo 64 changes, export over COM1 and reopen the last complete list on the next boot.
- [Decode PC keyboard input](docs/api/native.md#decode-a-pc-keyboard) with 40 bytes of state. Track held keys, distinguish repeats, translate US characters and send editing commands to the native line editor. [Boot with `rustv-os --keyboard`](docs/kernels.md#read-a-pc-keyboard) to receive keys alongside deadlines, serial input and disk completions.
- [Capture ACPI tables](docs/kernels.md#capture-firmware-tables) with `rustv-os --acpi`. A RustV kernel can inspect processor IDs, interrupt routes and PCIe configuration windows after switching page tables. The [boot report](examples/os/boot_card.rv) displays the detected hardware counts.

- [Pack named boot files](docs/kernels.md#pack-named-boot-files) with repeated `rustv-os --file NAME=PATH` arguments. [`std initrd`](docs/api/initrd.md) builds and checks standalone cpio archives. Kernels can [borrow names and payloads](docs/api/native.md#read-named-boot-files) without a heap.
- [Boot a RustV kernel](docs/kernels.md) with `make compiler-os` and `build/rustv-os` on x86-64 Linux. The [UEFI linker](docs/api/uefi.md) supplies the memory map, framebuffer, resource bytes, workspace and stack. The [boot report](examples/os/boot_card.rv) runs after firmware boot services exit. Choose [`.img` output](docs/kernels.md#build-a-boot-disk) for a GPT disk with a FAT32 EFI System Partition or `.efi` for the application alone.
- Experimental [`rustv-os --paging`](docs/kernels.md#use-four-level-paging) runs a source kernel with its own four-level x86-64 page tables and a stack guard in QEMU. [Native table operations](docs/api/native.md#prepare-x86-64-page-tables) map, translate, protect, split, merge and release ranges in caller-owned storage.
- [Combine a serial console with disk reads](docs/kernels.md#browse-a-disk-over-serial) in one RustV kernel using `rustv-os --serial --ata`. The [browser](examples/os/browser.rv) selects GPT and [primary MBR](docs/kernels.md#select-a-primary-mbr-partition) partitions, lists directories and reads files and ranges from the selected volume. Reuse the command parser, line redraw and escaped output in your own consoles.
- [Read files from a second disk](docs/kernels.md#open-a-file-on-a-second-disk) in a kernel. Open FAT12, FAT16 and FAT32 paths, [list names and aliases](docs/api/native.md#list-a-fat-directory-from-disk) and stream whole files or byte ranges with a fixed workspace. The [viewer](examples/os/disk_file.rv) accepts a GPT slot or a raw volume and checks the complete file while displaying a preview.
- [Find partitions in a kernel](docs/kernels.md#find-partitions-on-a-disk) using primary MBR slots or a sector-by-sector GPT reader. Read names, identifiers and attributes, recover from one damaged table and reject conflicting valid copies. The [partition map](examples/os/volumes.rv) displays the layout of a separate disk.
- [Read a second disk](docs/kernels.md#read-a-second-disk) with `rustv-os --ata` after firmware exit. The experimental x64 callback supports one read-only ATA drive with 512-byte logical sectors in QEMU. Plan unaligned reads, inspect device metadata and compute streaming CRC-32 and Adler-32 checksums without a heap. [Disk Survey](examples/os/disk_survey.rv) plots up to 128 samples.
- [Run a serial kernel](docs/kernels.md#run-an-interactive-serial-monitor) with `rustv-os --serial`. Handle COM1 events after firmware exit, format output into fixed buffers and edit UTF-8 commands without a heap. The [monitor](examples/os/monitor.rv) reports memory and PCI devices and reads FAT files over a serial terminal.
- [Browse FAT12, FAT16 and FAT32 volumes in a kernel](docs/kernels.md#read-a-fat-volume-after-boot). The [native reader](docs/api/native.md#browse-an-in-memory-fat-volume) walks directories and reads fragmented files in memory with 800 bytes of name storage. [Cabinet](examples/os/cabinet.rv) previews text and binary files.
- [Disk tools](docs/api/disk.md) read primary MBR slots, validate both GPT copies and build partitioned images. [FAT tools](docs/api/fat.md) create and inspect FAT12, FAT16 and FAT32 volumes with long names and file-range reads. The [inspector](examples/os/inspect.rv) checks an image without mounting it.
- The browser playground supports the five [UTF-16 conversions](docs/api/unicode.md#convert-utf-16-positions) from `std unicode`.
- [`std packed`](docs/api/packed.md) reads and writes signed or unsigned fields, fixed arrays and [nested records](docs/api/packed.md#embed-one-record-in-another), including in [synchronous modules](docs/embedded.md#scope). [Share a `.rvp` declaration](docs/kernels.md#share-a-binary-record) with a kernel or generate typed RustV using `rustv-os --emit-layout hosted` or `native`. Refer to earlier types in a file and read fields by path, as in the [partition table example](docs/kernels.md#describe-a-partition-table). [`source.identifier`](docs/api/source.md#sourceidentifier) checks names against the compiler's reserved words. [Generated record tests](docs/contract-tests.md#check-packed-records) compare hosted and native output with an independent wire image and verify that rejected writes leave the destination unchanged.
- [Cooperative kernel jobs](docs/kernels.md#run-cooperative-jobs) support priorities, saved state, event masks, deadlines, cancellation and bounded FIFO mailboxes in caller-provided memory. The [boot log viewer](examples/os/logbook.rv) displays a UTF-8 resource with two jobs. [Delivery tests](tests/contracts/kernel/delivery.rv) check bursts around deadlines and stale handles when a full queue reuses a slot.
- [Draw scaled panels](docs/api/native.md#draw-a-scaled-panel) in freestanding kernels with subviews, lines, disks, triangles, rounded rectangles and transparent text. The renderer checks the surface geometry again before drawing if its fields change.
- The [framebuffer console](docs/api/native.md#write-to-a-framebuffer-console) draws UTF-8 text, fixed-width numbers and scrolling logs without allocation. The [inventory kernel](examples/os/inventory.rv) shows PCI functions, CPU count and free memory on a UEFI screen.
- The [native module](docs/api/native.md#read-packed-fields-without-a-heap) reads packed fields in either bit order, checks boot records, manages physical frames and draws to pitched RGBX and BGRX surfaces. A [workspace heap](docs/api/native.md#allocate-temporary-buffers-in-a-workspace) supplies aligned zeroed storage with checked resize and release. The same RustV routines work in freestanding archives and synchronous modules.
- [Fixed-size arrays](docs/native.md#keep-fixed-arrays-local) now work inside `build-lib` and `emit-sync --slices` functions. This includes generic lengths, nested updates, indexed loops, `array_get` and `array_len`.
- [Buffers](docs/api/buffer.md) support aligned writes, disjoint edits and overlapping copies. [ELF](docs/api/elf.md) reads ELF32, ELF64 and static archives, writes ELF64 objects and executables, and checks static loads. [PE](docs/api/pe.md) inspects PE32 and PE32+ files and writes x64 EFI applications.

- [Capture pen and pointer strokes](docs/api/strokes.md) with pressure and time. Resample, fit, smooth, simplify, hit-test and clip paths into separate fragments.
- [Plot sampled signals](docs/api/plot.md) with `std plot`. Zoom around the pointer, preserve peaks and gaps on narrow displays, measure visible samples and find rising or falling threshold crossings.
- [Filter sensor streams and stereo audio](docs/api/dsp.md) with `std dsp`. Design Butterworth filters and equalizers, inspect frequency response, carry independent channel state across packets and smooth saved recordings in both directions.
- The [sensor library](docs/api/sensors.md) plans I²C measurements and decodes SHT3x, SHT4x, DS18B20, BMP280 and BME280 readings. Hosts can also [import it synchronously](docs/embedded.md#scope). [Read dual-channel recordings](docs/api/sensors.md#read-two-adc-channels) from a file or serial stream, track gaps across clock wraps and exchange checked text. [Trace Report](docs/boards.md#inspect-a-recording) converts captures to CSV or sends them to [Trace Scope](docs/lantern.md#inspect-two-sensor-channels) for filtering, zoom and edge navigation. [Sensor tests](tests/contracts/stdlib/sensors.rv) now recognize skipped channels on either side of a generated pressure pair and check calibration limits and temperature steps. The [climate logger](examples/iot/climate_log.rv) turns SLIP captures into CSV for Fieldbook.
- [Simulate a Modbus device](docs/api/modbus.md), exchange RTU or TCP frames, and check read, write and exception replies in RustV. Compile the [read-only register station](docs/boards.md#read-a-register-station) with configurable UART parity, width and stop bits. The AVR target supports `modbus.update_crc` alongside `math` with separate import names. [Generated Modbus tests](docs/contract-tests.md#check-modbus-frames) verify table updates, frame limits and serial recovery.
- [Arduino](docs/api/arduino.md) compiles a RustV subset for four AVR board profiles. [Carry state](docs/boards.md#carry-state-between-readings) from `setup` to `cycle` with a scalar or copy record. The [rolling meter](examples/arduino/meter.rv) reports the mean and range of the last eight ADC readings over serial. [Fixed arrays](docs/boards.md#keep-samples-in-a-fixed-array), helper parameters, `for` loops, option lookups and checked indices support sample buffers and computed EEPROM addresses. [Branch on readings](docs/boards.md#branch-on-a-reading) with guarded `match` arms, ranges, `if` expressions, `let … else` and chained `if let` or `while let` tests. Use [Timer1 clocks](docs/boards.md#schedule-a-reading-without-blocking), nonblocking serial I/O and checked, saturating or wrapping `u16` math to [capture two channels](examples/arduino/trace.rv). The [climate example](examples/arduino/climate.rv) checks both SHT3x sensor words before transmitting a reading. `make compiler-arduino` builds a file-only compiler. [Firmware tools](docs/api/firmware.md) read and write Intel HEX and UF2 and plan partial flash updates. The [sensor node](examples/iot/sensor_node.rv) accepts SLIP captures or a binary stream. SDK examples include the Arduino programs, sensor node and Horizon Press.

- [Source tools](docs/api/source.md) expose the compiler's scanner, literal conversion, delimiter matching and UTF-8 edits to RustV programs.

- [Device controls](docs/api/devices.md) handle wrapping timers, switches, encoders and calibrated sensor readings. [Serial framing](docs/api/wire.md) adds COBS, SLIP and CRC-16. Synchronous modules gain [encoding conversions](docs/api/encoding.md) for UTF-8, UTF-16, integers, Base64 and hex. The [MQTT 3.1.1 client](docs/api/mqtt.md) supports all three delivery levels, keepalive and in-memory session replay. [Packet tests](tests/contracts/stdlib/mqtt.rv) check topic filters, wire bytes, partial reads and per-field, packet and batch limits. [Session tests](tests/contracts/stdlib/mqtt_session.rv) check replay order, keepalive deadlines, pending identifiers and the shared 8 MiB limit. A [sensor node](examples/iot/sensor_node.rv) combines them over loopback TCP.

- [Stream uploads](docs/api/http.md#stream-an-upload) past 16 MiB with a decoded body limit and one sink per request. Validate headers before `100 Continue`, process blocks as they arrive and inspect trailers before publication. The [request decoder](docs/api/http_stream.md#read-a-request-in-blocks) also works without a socket. [Parcel](docs/web-forms.md#receive-a-delivery-in-parcel) saves browser uploads and PUTs in a new directory with a checksum receipt.
- [Resume uploads](docs/web-forms.md#resume-with-waypoint-and-carry) across restarts with tus 1.0 creation, deferred lengths, offset checks and typed error replies. `http.tus_store` publishes each PATCH atomically and serves ranges of completed files. Waypoint and Carry demonstrate pausing and resuming a transfer. [Upload tests](docs/contract-tests.md#check-resumable-uploads) check exact offset receipts, short writes, stale retries and ranges spanning two committed parts.
- [Receive HTTP responses](docs/api/http_stream.md#read-a-response) in pieces with interim headers, chunked bodies, trailers and protocol handoff. The [file receiver](docs/web-forms.md#receive-a-file) stages a local download until the exchange succeeds.
- [Serve files](docs/api/http.md#serve-a-file) and [resume downloads](docs/api/http_stream.md#resume-a-download) with conditional requests, bounded reads and single or multipart byte ranges. One handler can mix files, fixed replies and chunked streams on different routes.
- [Stream a response](docs/api/http.md#stream-a-response) with bounded workers, per-write timeouts and cancellation. The [HTTP/1.1 codec](docs/api/http_stream.md) reads requests in pieces and frames fixed or chunked replies. [Weather relay](docs/web-forms.md#watch-a-recording-arrive) demonstrates progressive HTML with labelled gauges and a resumable event feed.
- [Build audio players, videos with WebVTT captions and download links](docs/api/html.md#play-a-recording) from site-local paths in `std html`. Use [PCM levels](docs/api/pcm.md#measure-short-peaks) to measure peak ranges and RMS across channels and [draw an SVG waveform](docs/api/html.md#draw-a-waveform). [Listening Room](docs/web-forms.md#compare-a-recording-in-listening-room) compares an uploaded recording with two filtered takes and serves seekable WAV files.
- [Fieldbook](docs/web-forms.md) plots multiple uploaded CSVs with labelled [HTML charts](docs/api/html.md#upload-files-and-plot-readings). Read [multipart form data](docs/api/multipart.md) and [server-sent events](docs/api/sse.md) in chunks across all five targets. The full [HTTP SDK](docs/api/http.md#submit-a-file) can send and receive uploads, deliver finite event batches and read live event streams.
- [Web applications](docs/api/webapp.md) can route requests, bind form data and negotiate content. [HTML](docs/api/html.md) renders pages from the same field definitions as Lantern. The [HTTP server](docs/api/http.md#dispatch-a-request) adds JSON, forms, conditional responses and byte ranges. Try [Horizon Press](examples/web/horizon_press.rv) to design a print in a browser and retrieve the proof as PNG or JSON.

- [Form models](docs/api/forms.md) share field definitions and validation between editable drafts and complete submissions. [Layout](docs/api/layout.md) divides panels into weighted tracks, wraps items and finds the visible rows in a scrolling list. [UI panels](docs/api/ui.md) handle keyboard focus, text selection, pointer capture and submit or reset actions. [Print Studio](examples/lantern/print_studio.rv) demonstrates the [Lantern controls](docs/api/lantern.md#edit-a-form-in-a-window) with live previews and local saves.
- [Desktops](docs/api/ui.md#open-a-menu-or-dialog) route input to menus and modal forms, preserve focus and support type-ahead search in choice lists. [Tern Atlas](docs/lantern.md#edit-a-chart-in-tern-atlas) uses the Lantern desktop controls to edit and save a map with undo and redo.
- [Pan, zoom and resize two panes](docs/api/ui.md#pan-and-zoom-a-canvas) with keyboard or pointer input. [Loupe Studio](docs/learning.md#edit-a-sprite-in-loupe-studio) uses clipped Lantern sprites to compare a drawing with a local model prediction, undo strokes and export PNGs.
- [Scrollable forms](docs/api/ui.md#scroll-a-form) support nested panes, wheel and page movement, draggable scrollbars and automatic focus reveal. [Pane tests](tests/contracts/stdlib/ui_view.rv) check wheel movement across nested panes, clipped slider coordinates, drag capture and size limits. [Lantern](docs/api/lantern.md#scroll-in-a-window) draws and hit tests the same clipped controls. [Loop Room](docs/lantern.md#mix-a-loop-in-nested-panes) combines the mixer with a six-voice note grid, playback and local saves.
- [Virtual tables](docs/api/datagrid.md) support sortable headers, keyboard and pointer selection, paging and a draggable scrollbar. The [synchronous library](docs/embedded.md#scope) exposes the same navigation and selection rules. [Signal Desk](docs/lantern.md#inspect-rows-in-a-virtual-table) uses the [Lantern table controls](docs/api/lantern.md#browse-a-table) to browse 144 simulated readings and copy cells as CSV. [Table tests](tests/contracts/stdlib/datagrid.rv) check keyboard and pointer navigation, sort order and selections spanning the full row range.

- [Simulate 2D rigid bodies](docs/api/physics.md) with rotating boxes, discs, joints, contact events, sensors and swept disc queries. [Tide Pool](docs/lantern.md#bank-a-pearl-through-the-reefs) includes three playable Lantern levels and a replay.
- [Navigation](docs/api/navigation.md) adds weighted A*, shared routes to several exits, movement budgets, wall visibility and clearance for large actors. [Night Ferry](examples/lantern/night_ferry.rv) caches routes until the ferry sails or the pointer changes tile. Play it with Lantern or replay the [recorded voyage](examples/lantern/night_ferry.json).

- [Windpost](docs/learning.md#recognize-a-drawn-gesture) recognizes eight drawn signals with a GRU. Train and test the gesture reader in the SDK or fly the route in Lantern with the supplied model and replay.
- [Build and follow curved paths](docs/api/lantern.md#follow-and-pick-a-spline) in Lantern, orient sprites along a tangent and pick the closest point to a click. [Petal Post](docs/lantern.md#deliver-mail-in-petal-post) brings a Finch sprite sheet into a three-map game with a replay. The manual checks all 256 spline trials within the browser’s execution limit.
- [Cutline](docs/web-forms.md#pack-sprites-in-cutline) packs PNGs in a local browser editor. Download a sprite sheet and play [Reef Roll](docs/lantern.md#play-reef-roll) with your own creatures, or run the bundled 18-catch replay.
- [Pack sprite atlases](docs/api/atlas.md) from grids, connected alpha regions or individual images. Preserve animation offsets, add padding and edge copies, test hits and share named frames with Lantern through a directory or a single file. [Generated sprite tests](tests/contracts/stdlib/atlas_inputs.rv) check grid cells, diagonal connectivity and packed frame lookup.
- [Enlarge a sprite with Loupe](docs/learning.md#enlarge-a-sprite-with-loupe). Use a bundled 288-parameter model on a transparent PNG or each frame in an RVAT atlas, or train it from generated masks.
- [Prepare images for inference](docs/api/vision.md) in RustV. Resize NHWC tensors, normalize channels, map predictions back through padding and crops, group mask regions, suppress duplicate boxes and pair detections with labeled targets. [Process overlapping tiles](docs/api/vision.md#process-an-image-in-tiles) with a model callback, enlarge the interior and preserve transparent edges through interpolation. [Vision tests](tests/contracts/stdlib/vision_inputs.rv) check channel bounds, placement of restored masks, prediction order, alpha rounding and every tile callback.
- [Train a causal transformer](docs/api/transformer.md) in RustV. Score selected positions, continue prompts with cached keys and values, and export floating-point weights. [Store four-bit or eight-bit weights](docs/api/tensor.md#store-weights-in-four-or-eight-bits) and run [compressed decoders](docs/api/transformer.md#run-a-compressed-decoder) directly. [Compact Flags](docs/text-models.md#compare-weight-formats) compares file size and prediction changes. [Generated tests](tests/contracts/stdlib/transformer.rv) check training loss, token limits, archive byte ranges and the 16,777,216-parameter cap. [Flagwatch](docs/text-models.md#try-a-trained-model) includes a trainer, a saved model and an interactive Lantern example. Linux SDKs with a bundled backend now include the AI examples and their assets.
- [Train byte pair vocabularies](docs/api/tokenizer.md), map tokens to byte ranges and decode UTF-8 across token boundaries. The [text model guide](docs/text-models.md) shows how to prepare a batch of input and target IDs. [Tensor operations](docs/api/tensor.md#use-class-ids) accept class IDs for embedding lookups and cross-entropy loss. [Differentiate both](docs/api/autodiff.md#train-on-token-ids), rank classes and [sample predictions](docs/api/tensor.md#rank-and-sample-classes) with a temperature, top-k and cumulative probability.
- [Differentiate tensor graphs](docs/api/autodiff.md) with broadcasting, convolution, pooling, attention, dropout and clipped Adam updates. [Image models](docs/api/autodiff.md#train-a-tied-encoder-and-decoder) support grouped, depthwise, dilated and transposed filters, independent strides and borders, average pooling and pixel shuffle in both directions. [GRU and LSTM layers](docs/api/autodiff.md#carry-state-across-a-stream) process variable-length batches in either direction, continue streams and train through time. [SafeTensors](docs/api/safetensors.md) exchanges weights and training checkpoints. [Ink Lab](docs/learning.md) trains a convolutional classifier and runs it on a Lantern drawing pad.
- [Tensors](docs/api/tensor.md) support broadcasting, batched products, image filters and causal attention. [Dense networks](docs/api/neural.md) can learn from batches, report gradients, save a predictor or resume Adam from a checkpoint. Generated tests check closed-form gradients, partial final batches, finite outputs and the exact bytes of saved models and optimizer state. The [shape classifier](examples/shape_classifier.rv) trains and evaluates a small model without a download.

- The [RustV contract suite](docs/contract-tests.md) checks the core language and every tracked RustV function in the standard library and compiler. Repeatable trials compare results with reference models and exercise invalid inputs and output bounds. Git trials now check query arguments, timeouts and byte limits against private fixtures. Assertion tests check floating-point tolerances and reject fixture paths that leave the test directory. Kernel inventory checks now distinguish shared runtime imports from executable kernel sources. Measured runs count shared calendar and digest helpers once across suites. Reports credit color, checksum, file and URL tests for the functions they call during trials. Initializing the upstream Lantern and SDL repositories preserves the RustV source inventory and report fingerprint. The [stream tests](tests/contracts/stdlib/streams.rv) check buffer thresholds and closed file handles. [Error tests](tests/contracts/stdlib/error.rv) check that wrapping preserves system failures, descriptions stay lazy and repeated codes resolve to the nearest layer. [Desktop tests](tests/contracts/stdlib/desktop_input.rv) verify clipboard and notification limits with in-memory stand-ins. Generated disk and boot archives test GPT recovery, FAT allocation and CPIO names and ranges. Board tests decode AVR register writes and check the exact array and EEPROM limits used by direct reads, writes and optional lookups on all four boards. Physics tests check world capacity, clock accumulation, floating-point limits and the order of simultaneous hits.
- Generated cases check command diagnostics, exact version output, [named terminal colors, Unicode display widths and CSV tab stops](docs/contract-tests.md#check-display-columns), FAT32 free-space hints, fragmented FAT12 file reads, damaged long names, wildcard expansion, indexed CSV reads, TOML depth and integer limits, edits that preserve comments, color and address parsing, Unicode boundaries, replacement patterns and bounded random draws. A [RustV reference matcher](tests/contracts/stdlib/regex.rv) checks generated expressions. Other cases check text and byte offsets, capture order and replacement limits. The tests also check gzip output limits and file contents after failed copies and archive updates. [JSON trials](tests/contracts/stdlib/json_limits.rv) compare borrowed and owned reads, split UTF-16 escapes, edit deeply nested values and check numeric and byte limits. [Pointer trials](tests/contracts/stdlib/json.rv) check each escape and the path of a failed typed read.
- Web tests compare multipart fragments with the original upload, check when an event ID commits and count repeated IDs against the output limit. [HTTP codec tests](tests/contracts/stdlib/http_stream.rv) check binary response bytes and field and body limits. [Response trials](docs/contract-tests.md#check-http-response-boundaries) check fragmented reads, protocol changes and the exact header, trailer and chunk limits. [Server tests](tests/contracts/stdlib/http.rv) verify decoded form lengths, interrupted streams, completion counts and the exact JSON bytes sent and read after a binary prefix. Upload trials check callback order, rejection limits and worker counts with fixed-length and chunked requests. [HTML tests](tests/contracts/stdlib/html.rv) check escaped page fragments, progress and meter ranges and SVG chart coordinates.
- Model tests check class probabilities, gradients at repeated indices, clipped Adam updates, stale gradients and recovery from a SafeTensors checkpoint. They exercise integer and floating-point conversion limits and validate tensor ranks, slices and UTF-8 byte counts. SafeTensors trials check Unicode aliases, malformed ranges, signed zero and rounding at the limits of each narrower format. Capacity tests cover the header, directory and metadata limits. [Tokenizer tests](tests/contracts/stdlib/tokenizer.rv) compare learned rules with an independent count and check split UTF-8, dictionary files and exact size limits. [Tensor tests](tests/contracts/stdlib/tensor.rv) compare batched products, masked attention and image filters with independent calculations and check the output size limit. [Spatial tests](tests/contracts/stdlib/spatial.rv) check filter derivatives, overlapping pool gradients and pixel order. [Statistics tests](tests/contracts/stdlib/stats_series.rv) check median rounding, exact population counts and moving variance after a large translation. [Column tests](tests/contracts/stdlib/stats_columns.rv) check byte ordering, mode ties, failed batches, snapshot independence and the row and column limits.
- The [kernel suites](docs/contract-tests.md#check-native-and-sdl-kernels) test native memory, page tables, the EFI stack guard, SDL, rendering and audio through checked slices. [ELF tests](docs/contract-tests.md#check-elf-and-archive-records) check inline names, extended section indices and relocation bounds. Firmware tests check function ranges and source labels in generated UEFI images. [SDL input trials](docs/contract-tests.md#check-sdl-input-and-output-limits) cover partial samples, shared cursor updates, pixel layouts and drawing limits across all 73 public calls. New SDL tests check device limits, path and text conversions, Unicode case folding, [texture sizes and panel pixels](tests/contracts/kernel/sdl_graphics.rv). [Checksum tests](tests/contracts/kernel/checksum.rv) exercise the exported Adler-32 and CRC-32 wrappers separately from the native routines. [Pixel tests](tests/contracts/kernel/blit_bounds.rv) check floating-point conversion, signed overflow to half precision, blend modes and cache boundaries. [Input tests](tests/contracts/kernel/controls.rv) cover keypad conversion, keyboard modifiers, gamepad names and binding limits. [Event tests](tests/contracts/kernel/events.rv) check SDL routing, queue behavior and window transitions. [Audio tests](tests/contracts/kernel/channels.rv) check all 64 speaker layout pairs, in-place mixing, half gain, silence, channel maps and exact scratch sizes. [Pixel tests](tests/contracts/kernel/masks.rv) compare 29 formats with their channel names and widths, check byte-order aliases and verify output guards. [Video tests](tests/contracts/kernel/video.rv) cover all 64 format pairs. Further trials check alpha blending, palette limits and malformed BMP packets. [Serial editor tests](tests/contracts/kernel/serial_editor.rv) check the text and cursor after every key, partial characters, exact capacities and recovery after overflow. [Lantern tests](docs/contract-tests.md#check-lantern-without-a-display) exercise motion, routing, terrain, animation and generated assets without a display. Generated checks compare plain and binary PPM pixels, signed overflow behavior and decimal formatting limits.
- The [compiler fuzzer](docs/contract-tests.md#compare-numeric-literals-across-compiler-stages) compares emitted code for floating-point literals across stages. [Native table tests](tests/contracts/compiler/tables.rv) check integer widths, cursor limits and separator placement in decimal exponents. Generated draws also test zero-padded decimals, tuple projection bounds and operator widths at the largest index. Operator trials reject repeated non-shift tokens before `=` and distinguish `&& let` from identifiers beginning with `let` on every draw. [Compiled arithmetic and Boolean programs](docs/contract-tests.md#check-generated-arithmetic-programs) check precedence, results and operand order, including short-circuit evaluation, error propagation and deferred cleanup. [Call tests](docs/contract-tests.md#check-named-and-default-arguments) check 261 named argument orders with errors in explicit arguments and defaults. The `--calls` corpus checks valid label orders and the message, help and byte span of invalid calls across all three stages. [Range and formatting tests](docs/contract-tests.md#check-ranges-and-formatted-text) compare all eight integer widths, field evaluation order, Unicode padding and rounding at exact ties. [Runtime guard tests](docs/contract-tests.md#run-from-a-terminal) cover narrow integer operands, nested byte writes and UTF-8 slice boundaries. [Bit tests](tests/contracts/language/bits.rv) check shift counts, sign extension and mask updates across all eight integer types. The suite checks every signed byte pair against wider arithmetic and verifies that a failed nested edit preserves previous values.
- [Parquet reader tests](docs/contract-tests.md#check-parquet-pages) check compact Thrift lengths, nested metadata and Arrow offsets before reading column data. [Shard tests](tests/contracts/stdlib/parquet_storage.rv) compare nested schemas and exact 64-bit values after reconstruction. Generated pages check V2 counts, half floats, 256-bit decimals, dictionaries, nested row windows and delta encoding.
- [HTTP download trials](docs/contract-tests.md) verify file ranges, multipart bytes, conditional requests and worker counts on loopback. [Client tests](tests/contracts/stdlib/http_fetch.rv) check query encoding, content length, redirect limits, strict and lossy UTF-8 decoding and timeout overflow. [HTTP retry trials](docs/contract-tests.md#check-retry-dates-and-delays) verify date formats, rate limits, delay caps and precedence between headers. [Packed layout trials](tests/contracts/stdlib/packed.rv) check nested padding, generated reads and writes and the limit on combined record definitions.
- [Stream and filter tests](docs/contract-tests.md#check-stream-and-filter-bounds) check callback results, record recovery, multichannel sample counts, frequency response and intermediate overflow. Playback trials check whole frames, slot reuse, read and write failures and simulated timeouts without opening an audio device. [Socket trials](docs/contract-tests.md#check-tcp-and-udp) verify reply delivery after a half-close and cursor preservation on rejected reads. The local socket test also runs in deeply nested checkouts. JSON trials also check integer and real values at neighboring array positions and the first invalid index.
- [Panel tests](docs/contract-tests.md#check-panel-controls-and-panes) verify full-width slider rounding, keyboard edits, Unicode selections, pointer capture, nested scroll limits and focus after a dialog closes.
- [AVR instruction tests](tests/contracts/stdlib/arduino_math.rv) check arithmetic results and overflow flags, interrupted clock reads, serial polling, delay loops and EEPROM writes on all four Arduino profiles. Generated `let … else` sketches check the early return and exact SRAM writes on success. Record tests check every byte copied during a field swap and the combined storage limit for temporary copies and the stack. [Sensor tests](docs/contract-tests.md#check-sensor-recordings) check channel values, counter wraps, streaming recovery and recording size limits.
- [Compression tests](docs/contract-tests.md#check-compression-kernels) check Snappy and Zstandard blocks, malformed lengths, overlapping copies, page limits and writes outside the requested region. Test Lab includes both codecs under kernel coverage. [Gzip tests](docs/contract-tests.md#check-gzip-limits) construct DEFLATE streams with one-bit through fifteen-bit codes and check header lengths, checksums and shared output limits. [ZIP trials](docs/contract-tests.md#check-zip-records) verify member names, input and output budgets, compressed payloads and ZIP64 field limits. [Library archive tests](tests/contracts/stdlib/library_archive.rv) check streamed entries, path and size limits, directory order and both archive and file checksums.
- [Image trials](docs/contract-tests.md#check-image-formats) verify PNG interlacing, palette bounds, sample precision and QOI opcodes against independently constructed inputs. BMP checks verify color masks, row order and truncated inputs. Netpbm tests cover P1 through P7, including partial rows and 16-bit samples. TGA tests check palette bounds, interleaved rows and exact packet bytes. Canvas trials check aspect ratios, edge pixels and centered resizing up to the maximum screen coordinate. Palette trials check the order and closest pair of colors, duplicate swatches and the 256-color limit. They also check clipped DDS blocks, GIF color reduction, bitmap icon masks, JPEG scans and color interpolation, and TIFF strip, tile and offset limits. WebP cases cover all 14 lossless prediction modes, VP8 alpha filters, canvas placement and malformed chunk lengths. OpenEXR cases cover scanlines, tiles, multipart offsets, sample precision and all ten compression codes. AVIF trials check item offsets, frame and tile lengths, and independent color and alpha data. SVG trials cover XML and SVGZ input limits, geometry, filters, all 148 named colors and every pair of color and alpha bytes. [Quantization trials](tests/contracts/stdlib/quantized.rv) check packed weights, archived matrix dimensions and decoder scores. Test Lab now credits calls to each explicitly tested module in a shared suite.
- The [RustV byte mutator](docs/contract-tests.md#mutate-byte-inputs) runs up to eight repeatable edits per trial and reports the edit and offset on failure. Scanner, UTF-8 and Base64 tests verify token locations, malformed input handling and output sizes.
- [Scanner tests](docs/contract-tests.md#check-token-offsets) check byte offsets around Unicode whitespace, line comments and malformed UTF-8. [Generated type tests](docs/contract-tests.md#check-type-parsing) check qualified names, nested arrays, callback signatures, defaults and the error position after each incomplete argument list. The RustV generator checks sequence calls and references with up to 128 type arguments. `tests/compiler/compiler_fuzz.py --arguments` compares counts, aliases, diagnostic spans and emitted code on all three stages, including valid constructors with nested types. [Callback tests](tests/contracts/compiler/callbacks.rv) distinguish bare names, factories, hidden uses in strings and calls at the 128-token scan limit. [Bound checks](tests/contracts/compiler/bounds.rv) cover conflicting requirements, misplaced method labels and ambiguity between implementations. [Statement and expression tests](docs/contract-tests.md#check-statement-and-expression-parsing) check nested assignments, collection names that shadow constructors and the exact spelling of byte literals.
- [Pattern tests](docs/contract-tests.md#check-pattern-matching-and-diagnostics) check guard retries, signed ranges and captured lists. [Generated pattern heads](tests/contracts/compiler/patterns.rv) check local bindings, qualified variants and field payloads up to the 96-level nesting limit. Match and modifier errors check the recovery limit and UTF-8 diagnostic spans. Record trials verify duplicate aliases, missing or mistyped defaults and error columns after a multibyte character crosses a position checkpoint. [Control-flow tests](tests/contracts/compiler/diagnostics.rv) verify warning positions, nested exits and whether recovery preserves a binding used later. [Match coverage](tests/contracts/compiler/matrices.rv) now reports an unknown result for incomplete pattern tables and projections beyond 48 axes or 512 rows. [Enum tests](tests/contracts/language/variants.rv) check derived key order and nested payloads after edits. Decimal trials include exact powers of ten and rounding midpoints for both float widths.
- [Record tests](tests/contracts/language/records.rv) check aliases, defaults and field bounds across JSON, CSV and TOML. Run [`python3 tests/compiler/compiler_fuzz.py --records --native`](docs/contract-tests.md#compare-record-schemas-across-compiler-stages) to compare emitted schemas and check expected diagnostics on all three stages. The RustV compiler now pairs generic names and bounds up to the shorter list, matching the seed. Sequence tests check stable merges, callback order and lazy iterator reads. [Option](tests/contracts/stdlib/option.rv) and [result](tests/contracts/stdlib/result.rv) tests trace skipped callbacks, validation order and cleanup after success or failure.
- Run `make check-contracts` for an offline report or `make test-lab` to select suites and replay failures in a browser. Each run snapshots the RustV sources and rejects missing, duplicate or unexpected results. Measured SDK builds include the files needed to verify the pinned SDL sources offline. Coverage follows symlinks to the build directory so line counts match per-test records. It checks each property’s boundary and generated inputs in order, including batched tests and replays. Use [`--from-draw`](docs/contract-tests.md#repeat-a-failure) or **Load next range** to continue a seed without repeating the boundary inputs. With `--measure-stdlib`, the runner builds an isolated SDK from the snapshot even when only a function body changed. Printed replays preserve the measurement setting, seed and timeout. Test Lab shows the running suites, elapsed time and failures during a run. Choose 1 to 3,600 seconds per batch and retain that limit for replays and later draws. Test Lab distinguishes properties from fixed examples, filters suites by trial coverage and copies commands from live and saved reports. Select a function to review the tests that reached it and add related suites to your selection. Use [`--sdk-coverage`](docs/contract-tests.md#inspect-sdk-lines-and-branches) for lines and branch outcomes in the measured library, Lantern, directly linked sources and [slice kernels](docs/contract-tests.md#check-native-and-sdl-kernels). Kernel tests now reject a compiler whose embedded native sources differ from the test snapshot. Run `make compiler build/rustv2` to update the three stages. Search each section by function or file. Filter for missed trial coverage or sort by the number of missed lines or outcomes. Large lists show 50 functions at a time in the browser and in saved reports. A function tested in two builds shows both sets of results. Use **Refresh suites** in Test Lab to pick up test edits without running a job. Selections survive when the suite still exists. Expand **Tests or calls changed** to review added or removed tests and calls, see which tests gained or lost input trials and select affected suites for another run. Removed suites remain available for review.
- [Compare test results](docs/contract-tests.md#compare-test-results) in Test Lab. Choose any two recent runs with **Compare with**. Save the displayed comparison as standalone HTML or download one run as JSON. Open a case that started failing or passing, see repeated failures and compare functions reached during passing trials. For runs on the same sources, see the lines and branch outcomes reached by trials in just one run. Copy a rerun command or add changed suites to the selection. Use `--export current.json --baseline earlier.json` to compare two saved runs offline.
- Choose **Run full check** or use `--require-all` to require input trials on every measured compiler line and branch outcome. Trials must also reach every distinct RustV body under `core`, `stdlib` and `compiler`, including methods. Each named entry needs a trial hit in a test that references it directly or through a local helper. Test Lab shows the source line, the helper name when applicable and the trial result for each test. The report lists unmet requirements even when all cases pass. Use **Review compiler gaps** to open the first missed line or outcome and **Review missing calls** to find untested functions.

- [URL path segments](docs/api/url.md#work-with-one-path-segment) can be encoded and decoded in embedded modules, compiled WebAssembly and the playground. All targets share the RustV implementation. The native SDK also checks continuation paths and credentials in RustV after resolving the target.

- [Synchronous RustV](docs/embedded.md#scope) can convert text to a native path with `path` and check a host path for UTF-8 with `path_text`.
- The [station project](docs/station-project.md) demonstrates a bounded worker pool, live queue inspection, deadline replay and safe retry. Upgrade a versioned library with a named argument and CSV column change, then compare the native bundle and offline browser report.

- [`rustv console`](docs/toolchain.md#explore-a-library-in-the-native-console) opens a native session with the standard SDK or a local RustV library. Inspect signatures and inferred types, run expressions explicitly, keep bindings through errors and save the last successful experiment as a test.

- [`rustv bundle`](docs/application-bundles.md) builds a native application folder or ZIP with assets, libraries, notices, checksums and a report of host requirements. The RustV dependency reader checks ELF64, PE32+ and thin 64-bit Mach-O binaries without executing them. The Linux SDK can link against a relocatable runtime. Use [`fs.application_dir()`](docs/api/fs.md#locate-an-application-asset) to find files beside the executable.

- Use [`rustv sdk add console`](docs/portable-sdk.md#compile-console-programs-for-the-web) to compile text programs to standalone HTML or raw WebAssembly without installing Lantern. Graphics imports still select the matching Lantern Web target.

- [`tools/stdlib_progress.py`](PROJECT-CONTEXT/migration.md#measure-the-remaining-work) now reports how many public `std` functions have RustV bodies. Use `--json` for per-module names alongside the dependency inventory.

- Install the [portable HTTP client](docs/portable-sdk.md#add-the-http-client) with `rustv sdk add http` or `--from DIRECTORY`. Native kits can use the 24 `std http` client calls, including HTTPS, bounded streams and deadlines. Server calls require the full SDK.

- Measure clean, unchanged and edited source SDK builds with [`tools/bench_sdk.py`](PROJECT-CONTEXT/verification.md#time-the-sdk-build-itself). The tool checks which edits change the compiler and reports elapsed and CPU seconds for each build.

- The [`directory_tree` SDK package](docs/api/directory_tree.md) walks directories in bounded batches with a shared cursor. It reports depth, entry kind and skipped items, and leaves symbolic links unexpanded. The package and `fs.copy_tree` share a RustV walker that limits open directory streams to ten.

- The opt-in [`temp_space` SDK package](docs/api/temp_space.md) creates temporary files and directories with unique names. RustV chooses names from operating system randomness, retries collisions and leaves existing paths alone. Unix files and directories request owner-only permissions. Cloneable handles keep each entry alive until the final handle is dropped. RustV checks the full entry identity before cleanup in this package, [temporary directories](docs/api/fs.md#fstemporary_in) and the scratch directories used by Git, document extraction and login services. If identity capture fails, creation reports an error and leaves the unverified entry alone.

- [Compact native packs](docs/native-projects.md#smaller-development-binaries) optimize dependencies during preparation with `--compact`. Use `--strip-symbols` with existing development packs to remove symbols from linked executables.

- [Compare library APIs](docs/toolchain.md#compare-two-library-apis) with `rustv api diff OLD NEW`. Compare sources, projects or JSON references. Use `--json` in CI for breaking, compatible and unknown changes. `rustv doc --json` now identifies required trait methods.

- After changing only local package versions, `rustv project prepare PROJECT --reuse-pack OLD --pack NEW --previous-version NAME=VERSION` can reuse verified native dependencies. Repeat `--previous-version` for each changed package. Other manifest or lockfile edits still require a full preparation.

- Cargo projects can [export selected workspace libraries](docs/native-projects.md#precompile-workspace-libraries) with `--precompile`, `--export-pack` and `--library-key`. Use `--libraries-only` to skip the application, `--reuse-library-group` to retain unchanged dependencies or `--rebuild-libraries` after edits. Large pack inventories use up to four readers with `--jobs`.

- Cargo-backed projects can use [prebuilt dependencies](docs/native-projects.md#reuse-compiled-dependencies) with installed targets or a matching `--sdk-root` export. Reuse packs for a subset of applications and through compatible library updates. Windows GNU platforms built with `--prebuilt-runtime --embed-cargo` include resource and import library tools.

- Use `rustv capabilities [--json] [NAME]` to inspect calls, language features and installed modules. `rustv check --for MODE` and `rustv lsp --stdio --for MODE` locate incompatible uses and suggest alternatives. The manual, playground and VS Code extension share the same target information.

- Portable Rust hosts and program manifests can [select precompiled crates](docs/portable-sdk.md#compile-a-rust-host) by exact version or full archive suffix. Use `sdk-crates --versions` or `sdk-crates --variants` to list the choices.

- Multiple synchronous modules in one Rust crate can [share a runtime](docs/embedded.md#share-a-runtime-across-modules) with `--export-runtime`, `--use-root-runtime` and `--use-runtime crate::group::rustv`. Lists, maps and sets pass between modules directly. Invalid paths and Rust keywords are rejected before writing output.

- Synchronous modules can [parse numeric IPv4 and IPv6 addresses](docs/api/url.md#read-a-numeric-address) with `url.ip` and convert [UTF-16 text and positions](docs/api/unicode.md#convert-utf-16-positions). Both work in a standalone Rust host.
- [`rustv1 project generate-lockfile`](docs/native-projects.md#pin-dependencies-before-building) resolves a Cargo-backed project's dependencies and writes its source `Cargo.lock` without compiling packages. Pass `-- --offline` to use the local Cargo cache.

- Development checks compare compiler stages on pushes and pull requests. The six-host SDK suite verifies offline upgrades from both 0.0.4 and 0.0.9, including recovery from a corrupt download, project output and public signatures. The public installers continue to install 0.0.9. The source replay tool compares emitted code and lint reports with a reference compiler as well as across stages.

- [Task deadlines](docs/api/task.md#wait-for-readings-or-configuration) share one time budget through child tokens, blocked sends, group joins, retries and staged file publication. `task.select_pair` waits on two message types, cancellation and a timer. A losing branch leaves its message queued.

- [Virtual time](docs/toolchain.md#control-time-in-tests) lets native tests advance the scheduler, record checkpoints and replay the sequence in fresh processes. `rustv test --coverage` counts both outcomes of `if` and `?` and each `match` arm. Use `--workspace --lcov FILE` for one report and `--min-branch-coverage` for an independent threshold. [`--coverage-by-test`](docs/toolchain.md#measure-line-coverage) shows the source lines reached by each test. Test Lab can search the measured functions for each case.

- Native panic reports include [RustV frames and spawn sites](docs/toolchain.md#trace-a-native-failure). Use `rustv run --tasks FILE` and `rustv tasks [--json] FILE` to inspect live waits, parent tasks and queue capacity. Set `RUSTV_RAW_ERRORS=1` for the backend report.

- [Detailed file and TCP errors](docs/api/error.md#identify-a-system-failure) preserve the original cause. Use `error.kind` for portable handling and `error.os_code` for platform diagnostics. Existing calls continue to return text.
- `rustv lint` warns about discarded results. To migrate with `--deny-warnings`, handle or propagate each failure or use `let _ = call();` for an intentional discard.

- The editor and `check --fast` check generic captures, stored function inputs, spawned arguments and specialized trait implementations before a native build. For generic values moved into a task or stored closure, declare `T: send`. A library with `host fn` declarations gets a reminder to verify the host definition.

- [Generic array lengths](docs/language.md#generic-array-lengths) let functions, records, aliases, methods and implementations share a `const N` parameter. Lengths can be inferred or passed explicitly, including on a stored function.

- [Private record fields](docs/language.md#private-record-fields) restrict construction and updates to the defining module. Other modules can use a public factory and accessors. Editor completion and public documentation omit private fields.

- [Typed JSON and CSV migrations](docs/language.md#migrate-json-and-csv-records) accept earlier names with `alias`, apply `default` to missing fields and reject extra names with `strict`. Encoders write the declared names. CSV accepts the fixed-width integer types. [Generic CSV helpers](docs/api/csv.md#decode-named-columns) can declare `T: csv` for in-memory records or `T: csv + send` for streams. `rustv check --fast` reports missing schemas at typed calls. The editor suggests `csv` and can insert the missing bound even when the import uses an alias. Declare rows with `csv struct` and add the matching bound to generic helpers. Rename any existing `trait csv` to a name such as `CsvRow`.

- The [browser playground](docs/playground.md#understand-the-browser-target) runs the sensor peaks lesson with fixed-size arrays, generic methods, stored functions, default arguments and fixed-width integers. New examples cover checked arithmetic, shifts, conversions and bit counts.

- [Package imports](docs/language.md#import-a-module-from-a-dependency) select a dependency by key, as in `use local east.config as home;`. Libraries can export distinct types with the same name, keep module helpers private and reuse dependency keys. The editor resolves each declaration and can rename an explicit alias. For an ambiguous import, qualify the module by its dependency key. Mark a shared helper `pub` and import its module when calling across packages.

- [Offline libraries](docs/toolchain.md#share-a-library-offline) use `rustv library export`, `verify` and `import`. A versioned ZIP includes local dependencies, embedded files, declared assets, licenses, checksums and a relocatable lockfile. Import can verify a separate SHA-256 digest and switch versions with `--replace`. Dependency locks cover declared `assets` and `licenses`. RustV now writes and verifies v1 library archives, computes file hashes and checks native project fingerprints. Keep existing ZIPs for pinned imports. Re-exporting with the new encoder can change the digest.

### Changed

- The [library source index](core/README.md) groups implementation files and embedded tables by family. [SDK adapters](stdlib/README.md) group supporting files by subsystem and share record declarations in `stdlib/modules/types/`. Update direct file references such as `core/native_fault.rv` to `core/native/native_fault.rv`. Public RustV imports and module entry paths are unchanged.
- The [test index](tests/README.md) groups Python drivers by suite, programs under `tests/programs/<topic>/` and Node checks under `tests/browser/`. Update scripts that run individual files, for example `python3 tests/stages/type_arguments.py` and `node tests/browser/type_arguments.cjs`. Make targets and application test discovery are unchanged.
- The [build recipes](mk/README.md) are grouped under `mk/`. Run the usual Make targets from the repository root. Scripts that copy the Makefile to an isolated directory must also copy `mk/`. A duplicate RustV filename under `core/` now reports both paths.

- The [game SDK](docs/sdl.md#build-from-source) pins LanternEngine and RustV-SDL as submodules. Run `git submodule update --init stdlib/lantern stdlib/rustv-sdl` before building it from source. Linux links the direct RustV implementation and native bindings. The development SDK and the Linux archive both include the matching sources and executable Cargo and cross-compilation scripts in `sources/rustv-sdl/`. Pin updates check the engine’s own Cargo lock against the offline graphics dependencies before replacing either source lock. The core compiler and browser playground retain their offline source set.

- RustV checks cancellation and deadlines before polling paired channels, rotates the starting queue once per wait and stops at the first message. It controls task scope admission and preserves the first failure while accepted jobs drain. [Parallel maps](docs/api/task.md#tasktry_map) now fill available slots and stop new submissions on failure in RustV, returning successful results in input order. RustV also schedules retry callbacks, preserving the final error and checking cancellation during each wait. The SDK no longer depends directly on `futures-util`. Native Rust hosts importing it should declare it in Cargo.

- [Task caches](docs/api/task.md) update access order without a linear scan and release displaced values outside the lock. An exhausted slot revision returns false on publication. RustV also controls signal consumption, group draining, worker limits and retry steps. [Task trials](docs/contract-tests.md#check-task-limits-and-cleanup) check queue ordering, cache links, revision exhaustion and cleanup after job failures. Rust hosts should use `rv_signals` and the mark operations instead of locking the former set alias.

- [Git history and diff queries](docs/api/git.md) build their arguments, apply limits and parse results in RustV. RustV also traverses HEAD and checks entry, depth, path and tree byte limits. The full SDK keeps its existing read-only Git engine.

- [Assertions and fixture reads](docs/api/test.md) use RustV on native targets. Equality failures retain scalar values and caller locations. Approximate comparisons accept the tolerance boundary and reject nonfinite tolerances.

- [Process calls](docs/api/process.md) use RustV for shell selection, output bounds, exit status, pipe framing and decoding. A full 64 KiB diagnostic ending in LF stays intact. Longer diagnostics keep their prefix and the next read starts on a new line. [Process trials](docs/contract-tests.md#check-child-processes) check capture and pipe limits with short-lived copies of the test program.

- [TCP and UDP](docs/api/net.md) use RustV for numeric endpoints, resolver order, read and datagram limits, framed messages and write completion. A timed-out or oversized frame leaves its header and partial data available for a subsequent read. [Loopback tests](docs/contract-tests.md#check-tcp-and-udp) cover these operations without external services.

- The [WebSocket client and server](docs/api/net.md#netws_connect) use RustV for upgrades, fragmented messages, ping replies and shared close handling. Receive timeouts preserve partial messages and control replies. The decoder rejects invalid masking, nonminimal frame lengths and messages larger than 4 MiB. [WebSocket trials](docs/contract-tests.md#check-websocket-handshakes-and-frames) check those limits, fragmented UTF-8 and ping replies over loopback. Native Rust hosts importing `tokio-tungstenite` or `tungstenite` should declare them in Cargo.

- [Syntax trees](docs/api/syntax.md) use RustV for subtree ranges, node selection, direct fields and UTF-8 text limits. Nodes share the source buffer and keep their original preorder positions across filtered queries. RustV parses all nine languages with embedded grammar data. [Parser tests](docs/contract-tests.md#check-syntax-trees) check nested calls, raw strings, script boundaries, damaged input and edits to public node fields. Incomplete code and ambiguous expressions can produce different trees. Check for `ERROR` nodes and missing fields. Rust hosts importing `tree-sitter`, its grammar crates, `tree-sitter-language` or `streaming-iterator` should list them directly in Cargo.

- All 73 [SDL functions](docs/api/sdl.md) now run their checks and algorithms in RustV on native and web targets. Sprite drawing, pixel conversion, streaming audio, memory streams, controller bindings and calendar operations use the same pinned kernels. The SDK compiles those kernels once. Existing calls and record fields are unchanged. The [SDL contract tests](docs/contract-tests.md#check-native-and-sdl-kernels) exercise every public call.
- [Timer services](docs/api/service.md) now use RustV for scheduling, rollback, JSON storage and arguments for Windows shortcuts, desktop entries and LaunchAgents. Rust hosts importing `windows`, `windows-core` or `windows-result` should declare those crates in their own manifest. Loading a schedule rejects invalid intervals, including zero, before starting a job. Existing valid schedules keep their format. [Timer and vault tests](docs/contract-tests.md#check-timer-and-vault-state) verify rollback after launch and save failures, stored JSON and byte limits in temporary directories.

- [Vaults](docs/api/vault.md) now use RustV for all five operations and their JSON storage. Existing files and keys remain usable. Unix vaults share the SDK's AES-GCM provider. Rust hosts importing `openssl`, `openssl-macros`, `foreign-types` or `foreign-types-shared` should declare those crates in their own Cargo manifest.

- [Structured tracing](docs/api/tracing.md) filters events by target and level and records nested spans as JSON on full, portable, embedded and compiled web targets and in the playground. The four [task logging functions](docs/api/log.md) now format messages in RustV and keep their stderr output. [Generated tests](docs/contract-tests.md#check-task-logs-and-tracing) verify the output channel and task label, trace filters, JSON escaping and span limits. Rust hosts using `--sdk-crate tracing` should declare `tracing` in Cargo.

- [Named time zones](docs/api/time.md#show-local-time-for-a-utc-instant) use RustV on full and portable targets. `time.zone_offset` returns signed seconds east of UTC and `time.format_zoned` formats an instant with its local RFC 3339 offset. Parquet uses the same IANA 2025b data. [Time trials](docs/contract-tests.md#check-time-zone-boundaries) cover skipped dates, repeated hours, sub-minute offsets and both local year limits. Rust hosts using `chrono` or `chrono-tz` through `--data-libs` should exchange timestamps and zone names as text or declare the crates in Cargo.

- [Parquet](docs/api/parquet.md) checks typed JSON rows, writes Zstandard-compressed column pages, inspects schemas, projects columns and decodes nested V1 and V2 pages in RustV. The reader accepts uncompressed, Zstandard and Snappy pages, with the [page limits](docs/api/parquet.md#parquetread_page) checked before writing or decoding. Narrow projections can read a dictionary run that would exceed the 256 MiB expansion limit in full. The reader verifies first data page offsets and V2 null counts. Inspection rejects inconsistent row counts, columns outside the data section and footers larger than 128 MiB. Files include an Arrow schema and use a new writer identifier. Compare decoded values and schemas across SDK versions because row groups and file bytes can change. [Page tests](docs/contract-tests.md#check-parquet-pages) check numeric precision, truncated files, nullable field definitions and preservation of previous data after rejected writes. Use unique names, nonempty records and unquoted integers in the signed 64-bit range. Convert fractions, exponents and numeric strings before writing. The Rust `parquet::Field` type is now opaque. Construct fields through the SDK functions. Rust hosts importing `parquet`, Arrow crates or `lexical-core` should declare them directly. Gitbox writes a row group per repository with the same codecs and preserves earlier shards. Gitbox uses RustV to encode and read rewrite journals, shard manifests and worker messages. Existing manifest checksums remain usable. The [Rust consumer](ports/gitbox/compat/README.md) delegates shard transactions to the embedded worker. Rebuild any `GITBOX_RUSTV_BIN` override from the matching source. Gitbox also uses RustV for canonical filter receipts. The Rust worker helper `filtered_value` now returns `rustv_modules::json::Value` like `scan_value`. Use `.into()` to pass it to a host expecting `serde_json::Value`.

- The full and portable [HTTP clients](docs/api/http.md) now run request construction, redirects, retry decisions and response parsing in RustV. HTTPS retains platform certificate verification. Move credentials out of URLs and into headers on explicit requests. Omit `Host` and framing headers. `http.get_text` uses a 60-second deadline and follows at most ten redirects. Anonymous requests reject HTTPS downgrades at every hop. [Native Rust hosts](docs/embedded.md) can switch from `reqwest::Url` to `url::Url` and call `rustv_modules::http`. Declare `reqwest` in Cargo if you need its other APIs.

- The [HTTP server](docs/api/http.md#httplisten) and [loopback package](docs/api/local_http.md) use RustV to decode requests and prepare responses. Send origin-form targets, one Host field for HTTP/1.1 and unambiguous body framing. The fixed server keeps the configured body limit and accepts HTTP/1.0 with fixed lengths. [Listener tests](tests/contracts/stdlib/http_listener.rv) cover loopback addressing, fragmented requests and page bounds. Rust hosts importing `bytes`, `hyper`, `hyper-util`, `http-body-util` or `httpdate` directly should list them in Cargo.

- [HMAC-SHA256 and HKDF-SHA256](docs/api/crypto.md) use RustV on native targets, compiled WebAssembly and the playground. Verification requires a complete 32-byte tag. Native calls still run on workers.

- [Hashing](docs/api/hash.md) uses RustV for BLAKE3 snapshots, keyed hashes, key derivation and extended output on native targets, compiled WebAssembly and the playground. Native `hash.mapped` uses bounded reads and reusable workers. Keep the source file stable until it returns. [Hash trials](docs/contract-tests.md#check-hash-snapshots-and-file-ranges) check file splits, key lengths, reader positions and output windows through the largest byte offset. Rust hosts importing `blake3`, `rayon-core`, `memmap2` or their private dependencies should declare them in Cargo.

- Passing a list to a RustV implementation of text, bytes, CSV, JSON and other SDK operations can reuse its storage even when the caller keeps a copy. The first write still isolates the modified list. Reassigning a local with a call such as `rows = append(rows, i + 1)` can reuse its storage when the other arguments calculate values without reading it.

- RustV checks [clipboard writes and notifications](docs/api/system.md) and formats desktop messages. The helper protocols preserve the same byte limits, Unicode text and escaping.

- The [HTTP client](docs/api/http.md#httpjson_body) uses RustV to encode typed JSON requests and to decode the remaining response text with `json.decode`. Generic callers need the `json` bound. Rust hosts calling `rv_json_body` or `rv_read_json` directly need `Clone + Serialize + DeserializeOwned`.

- [Structured errors](docs/api/error.md) use RustV for context chains, codes, positions, reports and result conversion. `error.Location` supports equality. Native programs preserve original system failures. Synchronous and WebAssembly programs omit the OS error storage and constructors. Rust hosts calling `rv_capture`, `rv_explain`, `rv_with_context` or `rv_into_text` directly need a `Clone` payload.

- [Storage](docs/api/storage.md#upgrade-a-save) uses RustV for named slots, high scores, file serialization and version checks. The reader preserves exact JSON payloads and accepts older two-element saves. [Storage tests](docs/contract-tests.md#check-saved-data) isolate disk and memory sessions and check persistence after writes, quota limits, damaged saves and rejected upgrades. Errors for malformed envelopes can have new wording. The full native SDK retains `serde_json::value::RawValue` for Rust hosts. For a custom portable kit that uses this type in Rust, enable the `raw_value` feature in its Cargo build.
- [Text editing](docs/api/text.md#textchar_windows), line cleanup, number conversion and [substring search](docs/api/text.md#textfind) share RustV implementations across the native SDK, embedded programs and the web. [Decimal text](docs/api/text.md#control-decimal-precision) and typed CSV fields now share RustV number conversion. Both round directly to the requested precision. The parser usually converts up to 19 significant digits without allocating a digit list. [Decimal tests](docs/contract-tests.md#check-decimal-input-and-output) check parsing, shortest spellings, rounding and output length against exact integer calculations. Shortest decimal output, including compiler literals, usually needs only fixed-width arithmetic. [`text.decimal32`](docs/api/text.md#textdecimal32) writes a single-precision value in plain decimal so `text.parse_f32` can recover the original finite value, including negative zero. Fixed and scientific output preserve trailing zeroes and round halfway cases to an even last digit. Sliding windows retain only the returned strings. Text views and byte buffers share the same two-way matcher. [Splitting a view](docs/api/text.md#textview_split) reuses the search plan and keeps each field in the original buffer. [Case mapping](docs/api/text.md#textlower), alphanumeric tests and identifier splitting now use Unicode 18.0 on every target. If you stored derived keys using an older Unicode version, check for changes before rebuilding your index. For example, `text.upper("ɷ")` now returns `"꟝"` even with an older host toolchain.

- Native programs, embedded libraries, compiled web programs and the playground now use the same RustV code for [checked, saturating and wrapping arithmetic](docs/api/math.md#choose-an-overflow-policy), Euclidean division, checked shifts, rotations, [integer scaling and distances](docs/api/math.md#calculate-a-percentage-with-large-totals), [16-bit floating-point formats](docs/api/math.md#store-a-value-in-16-bits), angle conversion, classification, ordering, rounding and extrema. Hosted `math.fixed64` calls share the RustV decimal formatter with `text.fixed` and still accept up to 18 places. Equal inputs to floating-point minima and maxima now preserve the sign of the second argument on every target. [`math.mul_high`](docs/api/math.md#mathmul_high) returns the upper 64 bits of an unsigned product. Rust hosts using the removed checked, saturating, wrapping or `abs_diff` methods of `RvIntegerArithmetic` can use the underlying Rust integer type's methods or call the corresponding generic functions in `rustv_modules::math`.

- [Staged file writes](docs/api/fs.md#fscreate_text), archives, new SQLite databases and Parquet output now check the original file identity before publication and cleanup. If another file takes its place, publication fails and leaves that replacement alone. Keep the staging directory stable during the final check and rename. Desktop sessions, document extraction and Git LFS use private temporary handles with RustV cleanup. Rust hosts that import `tempfile` directly should declare it in Cargo.

- Native and compiled web programs use RustV for [JSON Pointer escaping and validation](docs/api/json.md#read-and-change-a-nested-value), [inclusive number checks and fixed-point output](docs/api/json.md#check-a-measurement). Dynamic trees, number parsing, typed and untyped reads, edits and redaction also run in RustV. Typed reads see fields in source order, including repeated keys. Converting a value or a selected subtree to a record avoids copying it into a second JSON tree. [Compressed snapshots](docs/api/json.md#save-a-bounded-snapshot) now size their streaming buffers to the decoded limit up to 64 KiB. An over-limit replacement preserves the previous file. `json.pointer` now rejects malformed escapes like the other readers. Write `/~02` for a literal `~2` key. Invalid UTF-8 diagnostics identify the first invalid byte. Rust hosts using the former Serde alias should convert explicitly between `serde_json::Value` and `rustv_modules::json::Value` with `.into()`. The SQLite packages use SDK values directly, and snapshot byte limits count the exact compact JSON tokens. RustV writes [JSON records](docs/api/json.md#encode-typed-records), lines and dynamic values with the same field order and floating-point precision as before. `json.value` now builds the dynamic tree in RustV. `json.next_record` and `json.decode_lines` use RustV for record boundaries and line numbers. Rust hosts calling these readers, `json.value` or the generic writers directly need `Clone + Serialize + DeserializeOwned`, matching RustV’s `json` bound. RustV also checks [raw fragments](docs/api/json.md#jsonraw_field) and finds stream boundaries. The playground supports `json.raw_field` and `json.raw_array`. Wrong container types now get a direct array or object error. RustV now formats paths, types and positions in decoding errors. The [JSON contracts](tests/contracts/stdlib/json.rv) check escaped field names, byte columns, array bounds and the original value after a replacement. Rust hosts that import `serde_path_to_error` directly should declare it in Cargo.

- [Regular expressions](docs/api/regex.md#capture-a-field-and-its-position) now compile, search and expand captures in RustV on native and browser targets. The playground also supports `regex.replace_bytes`. The [standard library example](docs/standard.md#examples) checks a label and prints a UTC timestamp on a native SDK. RustV now expands replacements one record at a time, preserving delimiters and resetting the limit at each boundary. [Regex tests](tests/contracts/stdlib/regex_budget.rv) check each ASCII class against all 256 bytes, Unicode boundaries and capture offsets. They check replacement limits and verify that a failed read or write stops processing immediately. Pattern diagnostics and compiled size estimates have changed. Rust hosts using `regex` directly should declare their own dependency and use the SDK functions for opaque RustV patterns.

- Later compiler stages now resolve [package imports](compiler/package_scope.rv) in RustV. A shared dependency counts once even when reached through multiple keys. Ambiguous imports retain the same ordered suggestions, including quotes around keys containing hyphens. Standalone playground exports use RustV to assign distinct module names and preserve local aliases.

- Later compiler stages now use [RustV](compiler/record_rules.rv) to check private fields, strict decoding, aliases and constant defaults on record declarations. JSON and CSV readers retain their existing field names and migration rules.

- [Structured diagnostics](docs/toolchain.md#read-source-diagnostics-as-json) use RustV to recover token ranges, calculate Unicode columns and render errors, suggestions and related locations. Later compiler stages reuse a position index across diagnostics in the same file.

- Later compiler stages use [RustV](compiler/operators.rv) to recognize all 29 binary and assignment operators, including split shift assignments and the boundary before `&& let`. [Generated operator tests](docs/contract-tests.md#check-generated-arithmetic-programs) check the opcode, token count and end of each assignment target. Later stages evaluate file constants, array lengths and repeat counts in RustV. [Constant tests](tests/contracts/compiler/constants.rv) cover forward references across files, the 64-level nesting bound, short-circuiting, signed limits and error locations. [Generated constant expressions](docs/contract-tests.md#check-folded-constants) verify all eight integer types and exact diagnostic spans against the selected compiler.

- Later compiler stages and the formatter use RustV to find quoted strings inside interpolation fields. An explicit stack keeps the existing nesting limit and preserves byte offsets for diagnostics, including fields with escaped quotes. RustV now emits [interpolated text](docs/language.md#put-values-into-text) into a single compiler buffer. Percentage fields still count the percent sign in the width and evaluate the value once. [Interpolation tests](tests/contracts/compiler/interpolation.rv) check nested byte spans, invalid scalar escapes, width and precision limits, and emitted format strings.

- [ZIP archives](docs/api/zip_writer.md) now support bounded reading as well as writing in RustV. `zip_writer.read` checks single-disk ZIP and ZIP64 files and returns name and byte pairs in directory order. The Windows checks now pass unsafe names to the reader without converting backslashes to slashes. Rust hosts using `--sdk-crate zip` or `--sdk-crate flate2` should declare those crates in Cargo. ZIP bytes can change across SDKs. Compare member names and contents when checking older archives.

- Native programs, compiled WebAssembly and the playground use the same RustV [image filters](docs/api/raster.md#rastergrayscale) for grayscale, threshold, tint, invert, clipped overlays, blur, pixelation, crops, flips and right-angle rotations. Identity blurs and single-pixel blocks share the original image. RustV resizing uses one floating-point row and filter weights in place of a full intermediate image. Thumbnail averages use 64-bit sums. RustV now detects image signatures and reads and writes QOI without the `qoi` crate. Invalid QOI runs beyond the last pixel are rejected. PNG encoding and decoding now use RustV. PNG output bytes can change. Compare decoded pixels for equality. Decoding checks chunk checksums and the end of the compressed stream. The playground and compiled web SDK no longer need the `image` crate. RustV also reads and writes farbfeld, TGA, Netpbm, DDS, Radiance HDR, Windows icons, GIF, JPEG, TIFF and WebP on all three targets. WebP output is lossless. Compressed bytes and decoded VP8 color rounding can change. Rust hosts importing `image-webp` should declare it in Cargo. OpenEXR reads the first flat RGB or luminance image with full-size channels. It writes uncompressed half-float RGBA. Encoded bytes and rounding of lossy samples can change. Rust hosts using `exr`, `bit_field`, `lebe`, `multiversion`, `multiversion-macros`, `target-features` or `zune-inflate` should declare them in Cargo. AVIF output uses lossless AV1 on every target. It can be larger than previous lossy files. Recheck file size limits and add Cargo dependencies for Rust hosts importing `image`, `ravif`, `rav1e`, `nom` or their private dependencies. [SVG and SVGZ](docs/api/raster.md#rasterize-a-vector-drawing) use RustV on native, web and playground targets. Check artwork for changes in edge coverage, named colors, filters and stylesheet handling. Use predefined or numeric XML references instead of a document type subset. Rust hosts importing `resvg`, `usvg`, `tiny-skia`, `png` or their private dependencies should declare them in Cargo. Request `pam` for RGBA. `pbm` and `pgm` now write monochrome and grayscale respectively, and `ppm` writes RGB. DDS preserves one-bit BC1 transparency. GIF palettes and compressed bytes can change. Rust hosts importing `gif` or `color_quant` should declare them in Cargo. JPEG keeps quality 75. Encoded bytes and decoded rounding can differ. Rust hosts importing `zune-jpeg` or `zune-core` should declare them in Cargo. TIFF applies orientation and converts associated alpha to straight alpha. Output uses one uncompressed strip. Rust hosts importing `tiff`, `weezl` or `jpeg-decoder` should declare them in Cargo.

- The [gzip package](docs/api/gzip.md) uses RustV for compression, decompression and checksums. The byte limit covers all concatenated members. [SVGZ images](docs/api/raster.md#rasterdecode_svg) use the same reader for the first member with an 8 MiB limit. Compressed bytes can differ from earlier SDKs. Compare decompressed content when checking archives across SDK versions.

- The [archive writer](docs/api/archive.md) and [JSON snapshots](docs/api/json.md#jsonstore_zstd) stream Zstandard blocks in RustV. Snapshot reads use the RustV typed JSON scanner across block boundaries, including keys, escapes and numbers split across reads. Writes use the same RustV string escapes and number formatting as compact JSON, without constructing the complete document in memory. [Generated snapshot tests](docs/contract-tests.md#check-json-snapshot-pages) check token boundaries, error positions and preservation of previously saved data. Parquet uses the same codec for Zstandard pages and a RustV Snappy codec, including files from earlier SDKs. Valid existing snapshots remain readable. The decoder rejects missing or unused Huffman bits. Recheck compressed size limits because the encoded bytes can change. Native Rust hosts importing `zstd` directly should declare it in Cargo. The archive writer builds GNU tar records in RustV. It rejects embedded NUL bytes in member names and link targets, including long names. An invalid member closes every copy of the writer and leaves the destination unchanged. Remove NUL bytes from generated names before exporting.

- [XML element and event readers](docs/api/xml.md) now use one RustV parser. File readers keep their shared cursor across partial tags, comments and references. The SDK no longer depends on `quick-xml`.

- All 35 [byte buffer functions](docs/api/bytes.md) have RustV implementations. Lazy and eager line reads share the same range rules. Printable runs retain the original byte offsets in both UTF-16 alignments. Native, embedded and browser builds preserve a leading byte order mark and replace malformed prefixes without losing the following character.

- A returned standard library call such as `text.view(value)` can take ownership of its final input without copying the string. This also works inside positional constructors and through module aliases. Earlier reads still retain their snapshots.

- All 30 [Unicode functions](docs/api/unicode.md) now have RustV implementations. Normalization, segmentation and column formatting use embedded Unicode 18 data. Lazy and eager traversal share one cluster reader with independent cursors. Word and grapheme views retain the source text. CSV tab stops preserve their per-scalar width and binary fallback. SDKs and application bundles include the Unicode data notice. Rust hosts that import `unicode-normalization`, `unicode-segmentation` or `unicode-width` should declare them in their own Cargo manifest.

- All 57 [command-line functions](docs/api/cli.md) now have RustV implementations. The native SDK and playground share the parser, help layout, suggestions and diagnostics. [Argument tests](tests/contracts/stdlib/cli.rv) check missing values, repeated flags and handling of `--`. Repeated values, defaults and explicit arguments stay distinct, and attached file options preserve native paths. The parser and [shell completion and manual page generators](docs/api/cli.md#clicompletion) validate the same command definitions. Regenerate completion scripts to follow nested commands and suggest visible choices. Manual pages keep the title on one line and omit hidden operands from the synopsis. Rust hosts that import `clap`, `clap_complete`, `clap_mangen` or `roff` should declare them in their own Cargo manifest.
- [QR encoding, rendering, detection and decoding](docs/api/qr.md) now use the same RustV code in the native SDK and playground. The reader follows tilted and reflected grids and uses the encoder’s alignment positions to recover damaged version 21 symbols. Rust hosts that import `qrcode` or `rqrr` should declare them in their own Cargo manifest.

- All six [usage-string parser functions](docs/api/docopt.md) now use RustV in the native SDK and playground. Unicode short options can take attached values without a panic. [Parser tests](tests/contracts/stdlib/docopt.rv) generate repeated commands, aliases and Unicode arguments and compare option suggestions with a full edit-distance calculation. Rust hosts that import `docopt`, `lazy_static` or `strsim` 0.10 should declare them in their own Cargo manifest.

- All 56 [sequence operations](docs/api/seq.md) share RustV implementations across the native SDK, synchronous hosts, compiled WebAssembly and the playground. Large groups in the playground use compiled RustV while preserving callback order. `seq.generate` checks that the entire list fits before calling user code.

- All 60 [option](docs/api/option.md) and [result](docs/api/result.md) functions share RustV implementations across the native SDK, synchronous hosts, compiled WebAssembly and the playground. The playground gains 31 operations and eight runnable guide examples. You can specialize every operation, including stored references such as `option.zip::<text, int>` and `result.err::<text, int>`.

- All 35 [color functions](docs/api/color.md) now use RustV, including parsing, conversions, gradients, perceptual distances, terminal styles and palette optimization. Native and web builds share the conversions. [Color input tests](docs/contract-tests.md#check-color-parsing-and-rotations) cover large rotations and malformed fields. Parsing rejects nonfinite angles and palette indices. Nonfinite rotations preserve the original color. Rust hosts importing `pastel` should declare it in Cargo. You can compare `color.Components` records for equality. The fast checker diagnoses access to private `color.Value` fields. Rust hosts should use the color module functions to convert opaque values.

- All three [WAV functions](docs/api/wav.md) now use RustV. They accept word-aligned metadata chunks, preserve multichannel speaker masks and allow comparing `wav.Info` records for equality. [Audio playback](docs/api/audio.md) uses RustV for decoding, choosing an output format, resampling, channel mapping, short writes and playback completion. The native SDK uses ALSA on Linux, Audio Queue Services on macOS and WinMM on Windows. Compiled web builds reuse the graphics engine’s locked browser bindings. The offline build now checks the web lock independently. Rust hosts importing `hound`, `rodio` or `cpal` should declare them in Cargo.

- The SDK and browser playground now use RustV for [TOML documents and queries](docs/api/toml.md#tomldocument), including dynamic parsing, ordered JSON views, fragments and edits. Array queries now use a compact numeric index. The playground no longer depends on Rust TOML crates. Rendering preserves original line endings and a missing final newline. Edits leave untouched fields in place and may introduce dotted keys. Document errors include a line and column. The playground also supports named table patches and single-entry restoration. Typed TOML records also use RustV. Field errors include paths such as `$.jobs[0].name`. Generic wrappers should declare `T: json`. Rust callers of these three typed functions need `Clone`, `Serialize` and `DeserializeOwned`. The SDK no longer imports `nom`, `toml` or `toml_edit` directly. Hosts using the removed `toml` or `toml_edit` bindings should declare them in their own manifest.

- All six [terminal functions](docs/api/terminal.md) now have RustV definitions, including color detection and stream selection for window size. Malformed hexadecimal colors containing non-ASCII text return `none()`. Rust hosts importing the removed `owo-colors` or `supports-color` bindings should declare them in Cargo.

- [Filesystem globs and in-memory filters](docs/api/glob.md) now run in RustV. On Windows [`cli.parse_args`](docs/api/cli.md#cliparse_args) uses RustV for quoting and wildcard expansion and runs directory searches on a worker. A question mark still matches a Unicode character in a filesystem pattern and a byte in a slash-separated filter. Rust hosts using the removed `glob` or `wild` bindings should declare them in Cargo.

- Generated [integer tests](tests/contracts/compiler/literals.rv) now include uppercase hexadecimal words and truncated eight-bit suffixes. Later compiler stages use RustV to check integer suffixes and ranges, round decimal literals at their declared precision, check and emit native numeric tables, read data modifiers and emit enums, derived traits, byte literals, typed CSV schemas and [record attributes and defaults](docs/language.md#migrate-json-and-csv-records), recognize reserved names and find the end of expression fields and format suffixes in interpolated strings. The native console shares those rules.

- Portable native SDKs now include [`std process`](docs/api/process.md) for launching programs, capturing command output and exchanging lines with child processes. Executables and shells come from the host.

- All 46 functions in [`std ids`](docs/api/ids.md) and [`std uuid`](docs/api/uuid.md) now have RustV definitions. These include ULID sequences, BSON ObjectIds, NanoID, both CUID generations and UUIDs. Rust hosts importing `ulid`, `bson`, `hex`, `cuid`, `nanoid` or `uuid` should declare them in their own Cargo manifests, including hosts using the portable data profile. Use the public byte conversions to exchange ULIDs, ObjectIds and UUIDs with other libraries.

- RustV computes [population summaries and medians](docs/api/stats.md), including rolling windows and numeric column medians. The `stats.Series` and `stats.Summary` values support equality. RustV validates column selections, classifies byte fields, combines snapshots, adds exact signed 128-bit totals and ranks values. Numeric columns share the decimal reader with typed CSV. [Column tests](tests/contracts/stdlib/stats_columns.rv) check missing values, merged summaries and byte extrema after numeric overflow. A small ranking limit bounds the number of candidates without copying every frequency. RustV schedules `stats.describe` batches in selection order and defines the fallback for `task.cpu_count`. The host reports process parallelism through the system runtime. The SDK no longer bundles `num_cpus`, `threadpool`, `crossbeam-channel`, `notify` or `filetime`. Native Rust hosts using these crates can declare them in their own Cargo manifests.

- Native project packs can include the development dependencies for
  one binary or library unit-test target. Prepare once, compile the
  harness with `build` or run matching host tests with `test`.
  Packages without development dependencies can reuse an existing
  application pack with `--test-from-build` and a new output directory.

- RustV now checks [stream](docs/api/io.md) read sizes and seek distances, retries interrupted chunks and controls the extra byte used to detect overflow. It also controls byte peeking and consumption, standard input limits, cursor queries and closing. The same rules apply to scoped and shared readers. RustV also closes scoped readers and commits or discards scoped writers after the callback. Generated tests check that failed opens skip the callback, callback errors preserve the destination and no temporary files or usable handles remain. Standard input, buffered lines and delimited byte fields use RustV to identify line endings and resume after an oversized record. RustV also applies the 64 KiB prompt limit and keeps the last lines of a text file in a circular buffer. Writes resume at the exact byte after a short transfer. RustV retries interrupted writes and flushes without duplicating output. [Staged writers](docs/api/io.md#iostage) use RustV to preserve permissions and order cancellation, replacement and directory sync. Unix sockets and Windows named pipes share RustV [line framing](docs/api/io.md#iolocal_read_line) and reply limits. RustV now feeds [background file streams](docs/api/fs.md#stream-a-file-in-the-background) and stops the producer after a terminal error or receiver closure.
- All four [glob functions](docs/api/glob.md) now use RustV. Native path prefixes keep their Unicode positions. Copies of a cursor share progress and release the pattern after the last pending entry. Generated cases compare interleaved reads with `glob.paths`.
- RustV now validates [relative paths](docs/api/fs.md#fschecked_join) and sibling names, classifies filesystem entries, reads permission bits and orders directory listings. RustV selects folders and sorts relative names in regular-file walks. Scoped reads check the file size before and after reading. RustV sorts native directory entries, checks file types and rejects stale stamps before deleting a file. [Staged text updates](docs/api/fs.md#fsstage_text) use RustV for size and permission checks, replacement decisions and checks before the final rename. [File and directory copies](docs/api/fs.md#fscopy_file) now use RustV for byte limits, permission selection and source checks before publishing the destination. RustV also coordinates [temporary directories](docs/api/fs.md#fsbuild_dir), including checks before a builder runs and before a staged directory moves into place. The native view keeps non-UTF-8 paths. The text view checks its entry count and byte limit as it reads. [Bounded reads](docs/api/fs.md#fsread_bounded) and [stamped searches](docs/api/fs.md#fsfind_stamped) now use RustV for size limits, ranges and matches across blocks. RustV also selects [replacement permissions](docs/api/fs.md#fsreplace_text_exact) and controls when a staged file becomes visible.
- All 15 [random functions](docs/api/random.md) use RustV, including indexed draws, sampling, shuffling, noise, range checks and HC-128 streams. Native calls get entropy directly from the operating system. Seeded calls preserve 0.0.9 sequences. You can specify the item type in `pick`, `sample` and `shuffled`. Rust hosts importing the removed `rand`, `rand_hc` or `byteorder` bindings should declare them in Cargo. Native `to_le_bytes` and `from_le_bytes` also cover fixed-width byte conversions.

- [CSV streams](docs/api/csv.md#iterate-over-a-text-file) and in-memory readers now use the same RustV parser. RustV handles raw and typed reads, header replay and batch limits. A partial batch preserves the next error across header requests and zero-length skips. Existing indexes remain usable. Memory indexes store offsets directly, avoiding a serialization step for each row. RustV stages index and file writes, checks schemas across batches and shares byte rows without copying their field lists. RustV collects typed records, converts numbers at their declared precision and quotes fields for all writers. In-memory encoders write short rows directly into 16 KiB blocks, avoiding a separate output allocation for each line. Rust hosts importing `csv` or `csv-core` should declare them in Cargo. Rebuild generated records with the matching SDK. For handwritten Rust adapters, declare `Record::COLUMNS` with `csv::column::<T>(name, defaulted)`, provide `csv_fields` and `csv_record`, and implement `Cell::KIND`, `encode` and `decode` for custom cells. [Tab alignment](docs/api/csv.md#csvalign_tabs) checks the expanded size before allocating the output. The SDK and playground share [RustV byte-row encoding and decoding](docs/api/csv.md#csvencode_rows), text parsing, dialect defaults, row quoting and alignment. Binary fields retain their original bytes under all four quote policies. Rust hosts importing `csv-index`, `filetime` or `tabwriter` should list them in their Cargo manifest.

- Column extrema, means, population variances and their parallel merges now run in RustV. The SDK no longer bundles `streaming-stats`. Native Rust code importing that crate directly can declare it in its own Cargo manifest. RustV `stats` calls are unchanged.

- Small helpers that construct options and results can now run without allocating a separate future for each call. Recursive calls inside constructor arguments retain their indirection.

- The compiler reads declaration types, callback signatures and associated trait arguments in RustV. The same parser locates individual type arguments for bound checks. [Generated declarations](docs/contract-tests.md#check-declaration-types-and-bounds) check nested types and the exact location of each failed bound across compiler stages. The Rust bootstrap retains its own implementation.

- The compiler now decides in RustV when to borrow values for comparisons, indexing, text loops, joins, buffer and JSON reads. Simple byte, scalar and length reads on [text views](docs/api/text.md#textview_byte) borrow the backing string. A text slice with simple bounds copies only the selected bytes. If a bound can change the input, the slice still uses the original value. The independent Rust bootstrap retains the same rules. [Generated read tests](tests/contracts/compiler/borrowed.rv) check the emitted calls, missing bindings and the 64-item limit for joining borrowed strings.

- Repeated [native project builds](docs/native-projects.md) check both the editable source and the generated Rust against the current importer before reusing a translation. `project import SOURCE -o PORT --keep-lowered` optionally saves the checked output for build tools.

- Compiled WebAssembly and the playground now support [URL parsing, resolution and scoped continuations](docs/api/url.md). They share the native RustV parser with Unicode 18 domain mapping, Punycode and canonical numeric hosts. Parsing rejects Unicode labels that would exceed the 2,000-byte Punycode payload limit on reloading. [URL trials](docs/contract-tests.md#check-url-normalization-and-transport-fields) check normalized records, origin boundaries and transport fields. Opaque paths escape a final space before a query or fragment. All targets parse and format `url.ip` literals in RustV, including IPv4-mapped IPv6 addresses, canonical zero-run compression and network-order octets. [CIDR networks](docs/api/url.md#check-a-cidr-block) have inclusive endpoints, address membership and subnet containment. Playground programs can use the same calls and inspect the nested IP records. Tests check each IPv6 prefix length bit by bit. Rust hosts using `ipnet` through `--data-libs` should exchange CIDR text or declare the crate in Cargo. Rust adapters should construct `rustv_modules::url::Value` through `rv_parse` and use `rv_text` for serialization. Hosts using the external `url` crate directly should list it in Cargo.

- [RFC 3339 parsing and formatting](docs/api/time.md#timeparse_rfc3339) and [file modification times](docs/api/file_metadata.md) use a shared RustV calendar. Package-only upgrades of `file_metadata` no longer require a precompiled `chrono` library. Rust hosts can still request it with `--data-libs`.
- The full SDK now uses the same reqwest 0.13 and Rustls transport as the optional HTTP client and native Lantern hosts. Check local HTTPS trust settings when moving from the previous native TLS backend. Both clients use RustV for [form and query encoding](docs/api/http.md#httpquery), request URL and header checks, Link parsing and [retry delays](docs/api/http.md#httpget_retry_all), including HTTP dates, rate-limit resets and server delay limits.
- [Byte search](docs/api/bytes.md#bytesfind), splits, prefix and suffix checks, set membership and histograms now run in RustV in the SDK and standalone synchronous modules. File searches reuse the same matcher across read boundaries and can take [longer on large files](PROJECT-CONTEXT/migration.md#byte-search). The SDK and browser builds no longer depend directly on `memchr`.
- Native, compiled web and playground programs share RustV implementations of [integer fields](docs/api/encoding.md#encodinguint_le), UTF-16 decoding, hexadecimal, Base64, [SHA-1](docs/api/encoding.md#encodingsha1) and [SHA-256](docs/api/encoding.md#encodingsha256). The SDK uses the same code for file digests, GitBox storage, component verification and build cache records. Existing files and receipts remain compatible. Large files can take [longer to hash](PROJECT-CONTEXT/migration.md#file-digests). The browser builds no longer need the `hex`, `base64`, `sha1` or `sha2` crates. Run `python3 tools/stdlib_progress.py` to inspect remaining dependencies.

- Direct loops over code points, lines and words can borrow immutable strings and fields. Mutable inputs keep their initial snapshot. `unicode.utf16_len` counts ASCII text in one pass.

- Method calls share a typed RustV representation for checking and translation. The compiler reports `E0599` for missing methods and `E0061` for incorrect argument counts at the method name.

- The editor and `watch check --fast` reuse unrelated functions across record, trait and method edits. The editor waits 2 ms for an isolated change and still groups bursts of typing. The [benchmark tools](docs/toolchain.md#replay-editor-changes) report maximum edit latency and compare 100-file native builds.

### Fixed

- [`rustv-prototype`](rustv-prototype) can check and run programs that import Lantern again after the texture helper moved to `core/lantern/`.

- [Git searches](docs/api/git.md#gitgrep_tree) now preserve newlines inside file names in both working trees and committed revisions. Bounded HEAD snapshots mark drive-prefixed path components invalid on every host. Check `entry.valid` before using `entry.path`.

- [`sdl.mix`](docs/api/sdl.md#sdlmix) rejects buffers that end partway through a sample, including at zero gain. Pass a whole number of samples in each buffer.
- Manual search ranks whole words in guide and API descriptions ahead of partial names after a dot. Searching for `tar` selects the archive guide and `archive.create` in the API scope.
- The [standard module list](docs/capabilities.md#find-a-library) and [embedded import table](docs/embedded.md#scope) list Modbus. [The cross-stage check](tests/stages/module_targets.py) includes the JSON string helper used by tracing. The compiler type catalog now reflects comparison support for RustV records in `git`, `net`, `process` and `sdl`.

- [WAV readers](docs/api/wav.md#wavinfo) now reject frame sizes that cannot be split evenly among channels and extensible headers with more valid bits than the sample container. Use a whole number of bytes per channel and declare the storage width separately from the valid precision.

- Five [native examples](docs/api/native.md) now generate matching C headers and Rust slice modules on all three compiler stages. They keep RustV canvas, timer and input records inside the kernel and export values supported by the native interface.
- The playground's generic JSON decoder test runs without filesystem access again. All three native compiler stages also check compressed snapshot storage in a separate program.

- [Parquet index pages](docs/api/parquet.md#parquetread_page) now enforce the 320 MiB limit. The [level decoder](tests/contracts/stdlib/parquet_levels.rv) rejects out-of-range offsets even for required columns and checks counts before calculating bit and byte ranges.
- The built-in 5 × 7 console font draws a continuous diagonal on capital `N`, including text on scaled kernel canvases.
- The [module inventory check](tests/stages/module_targets.py) includes the URL address parser when checking synchronous dependencies.
- The [playground](docs/playground.md) now draws 14 additional punctuation marks in the Lantern pixel font, including percent signs, braces and angle brackets. The Enter key now works in Reef Roll and Tide Pool. Use `Return` in [replay files](docs/lantern.md#write-an-input-sequence).
- [Lantern Web and the playground](docs/lantern.md#give-the-game-a-sound) now agree on playback timing across updates. Short frames carry their fractional sample time forward, overlapping clips keep their tails, and a voice finishing on an update boundary stops on time. The offline manual tests also check the length of each burst across replay frames.
- The local Lantern SDK now includes all native project helpers. Offline SDK builds can also use the engine submodule without resolving its working directory outside the build sandbox.
- The Linux Lantern packages include the compiler plug-ins used by the engine. Installed SDKs can compile graphics lessons and games that previously failed to load the engine library.
- Constructor payload errors point to the enum variant in calls such as `Request::<int>::Clear(1)`. The compiler now checks payloads, positional and named arguments, missing variants and spelling suggestions in RustV. [Constructor tests](docs/contract-tests.md#check-enum-constructors-and-spelling-hints) verify field lookup bounds, diagnostic spans and spelling ties across all three stages.
- The driver exits cleanly when a reader closes a pipe early during `--help`, `--version`, `--sdl` or `--lantern`. Other write failures still produce an error. The compiler and manual checks now cover [URL record operations](docs/api/url.md) on web targets.
- The portable SDK and optional HTTP client build with the same Tokio runtime after the URL parser change.
- Console and graphical WebAssembly programs can use the HTTP streaming codec without linking a native socket runtime.
- The [SVG reader](docs/api/raster.md#rasterdecode_svg) resolves IDs ending in XML character references and preserves actual trailing whitespace. Wide erosion and dilation filters now reach pixels at the opposite edge of the image.
- The Lantern SDK checks compare source card and color study pixels after decoding. Equivalent PNG row filters now pass while even a one-byte color change fails.
- The offline manual opens the [LanternEngine and RustV-SDL revision files](docs/lantern.md#build-the-development-sdk). This fixes the manual build after the switch to pinned game sources.
- `make docs` now generates the encoding, URL and UUID modules needed by the Playground on a fresh checkout.
- A private record constructor with explicit type arguments now reports `E0451` at the constructor name. [Field visibility tests](docs/contract-tests.md#check-field-visibility-across-modules) compare diagnostic spans, field updates, patterns and public methods across compiler stages.
- The [embedded module checks](tests/stages/module_targets.py) follow imports through every file in a synchronous module, including the byte operations in quantized tensors. The missing Lantern SDK test now uses a small input to keep its timeout independent of the full callback example.
- The [named-argument checks](tests/stages/standard_labels.py) use a CSV record for typed reads and writes. This restores the compiler test that reverses the argument order of each standard call.
- The [stream reader](docs/api/io.md) checks record limits before adding space for line endings. It rejects oversized replies, short exact reads and skips beyond the requested distance.
- [Web header readers](docs/api/webapp.md#choose-a-representation) now accept only spaces and tabs as optional whitespace. Strip line endings before parsing a field. [Request tests](docs/contract-tests.md#check-web-request-limits) cover routing, query limits, media weights, entity tags and byte ranges.
- [Stroke timestamps](docs/contract-tests.md#check-stroke-timing-and-limits) retain low bits when interpolating across long time spans. Distance queries, hit tests, clipping and resampling round half ticks toward the later sample.
- [PCM mixing and DC removal](docs/api/pcm.md#prepare-a-mono-clip) preserve quiet values through cancellation. `pcm.remove_dc` returns an error if centering finite samples would round a result to infinity. Reduce the gain before centering such clips.
- [`pcm.levels`](docs/api/pcm.md#measure-short-peaks) keeps the root mean square of each column within the sample magnitudes and preserves the contribution of quiet samples around a peak. [Regression tests](docs/contract-tests.md#check-pcm-levels-and-media-previews) also verify waveform coordinates, media addresses and caption limits.
- [Sample sums and means](docs/api/stats.md#choose-a-typical-value) retain small readings when much larger terms cancel or leave a moving window. A temporary overflow no longer discards the remaining readings. Weighted means now retain low-order terms when large products cancel or a weight ratio underflows. Sums and means round once, including at the overflow boundary.
- [Plot summaries](docs/contract-tests.md#check-plot-limits) keep the root mean square within the sample magnitudes and at least as large as the absolute mean. Tests cover nearly identical readings, gaps, zoom limits and the maximum sample, point and crossing counts.
- [JSON numbers](docs/api/json.md#jsondecode) round to the requested precision. A large ID stored as a real number keeps its value on a second read. Reading an overflowing `f32` now returns an error. The playground checks the original spelling of numeric and Boolean object keys. [Generated tests](docs/contract-tests.md#check-json-numbers-and-record-boundaries) cover rounding, edited JSON and CSV records, and compressed snapshots.
- [Stamped reads](docs/api/fs.md#fsread_stamped) validate the returned byte counts. File searches reject a window size that would overflow and a match outside the bytes read. New [file tests](docs/contract-tests.md#check-file-limits-and-replacement) check those limits, directory display budgets and the order of writes and error handling.
- `make check-os` allows slow firmware starts and waits for the serial emulator to exit after a failed handshake. Failures include the exit code and boot trace.
- The [RustV floating-point token reader](docs/contract-tests.md#compare-numeric-literals-across-compiler-stages) now agrees with the seed compiler when an invalid suffix contains a decimal point or exponent marker. The tests check all 65,536 byte pairs after `f`.
- [Explicit type arguments](docs/language.md#explicit-type-arguments) now work for `json.read_zstd`, `json.store_zstd` and stored JSON decoders. Generic wrappers that read or write a snapshot need `T: json + send` to move values between threads.
- The [FAT reader](docs/api/fat.md#fatlist_dir) preserves a final code page 437 nonbreaking space in a short name, extension or boot label. Previously it could treat two different files as an ambiguous name. Trailing control bytes in short names now produce an error.
- [CSV writers](docs/api/csv.md#csvencode_rows) preserve literal escape bytes inside quoted fields, including a final escape before the closing quote. This prevents a reader from dropping bytes or merging fields and records. [Record tests](docs/contract-tests.md#check-csv-records) check all four quoting modes, integer limits, aliases, malformed text and output block boundaries.
- The API catalog and generated tests distinguish `json.keys` and `storage.keys` when both compile into the same module. Each operation now reports its own RustV source and test coverage.
- Linux Lantern SDKs now include the replay files beside [Lantern examples](docs/lantern.md), including Loop Room, Print Studio, Signal Desk and Tide Pool.

- `rustv api diff` and `rustv console` compile each embedded source separately so imports in shared compiler code work in an installed SDK.
- Assignments such as `w = buffer.append(w, b"x")?` can reuse the writer with byte and hex literals. This avoids copying all preceding chunks on each append. [Buffer tests](tests/contracts/stdlib/buffer.rv) check saved writers, overlapping patches and exact capacity limits.

- [Incremental JSON streams](docs/api/json.md#feed-a-stream-in-chunks) wait for another chunk after a minus sign, decimal point or incomplete exponent. Finishing still reports a truncated number.
- Rust hosts linking the standard SDK can include `emit-sync --slices` code with native numeric tables again. This fixes the Lantern build with the built-in console font.
- `rustv check --fast` now reports `E0109` on a type parameter used with type arguments, including inside a `where` clause. [Generated diagnostics](docs/contract-tests.md#check-pattern-matching-and-diagnostics) verify the source span and check that a generic record in the same position still compiles.

- [`layout.fit`](docs/api/layout.md#layoutfit) chooses the limiting axis before rounding. An 11 by 12 image now fits a 10 by 10 box at 9 by 10. [Layout tests](tests/contracts/stdlib/layout.rv) also check weighted shares, clipped rows and the limits on tracks and grid cells.
- [Vector normalization](docs/api/matrix.md#matrixnormalize) preserves direction even when the length overflows or rounds to a subnormal value. `matrix.least_squares` now rescales tiny rotations, columns and observations. [Matrix tests](tests/contracts/stdlib/matrix.rv) cover mixed scales, malformed storage and nonfinite results.


- [`tween.lerp`](docs/api/tween.md#tweenlerp) preserves equal finite endpoints even at the largest finite positive and negative amounts. [Curve tests](tests/contracts/stdlib/tween.rv) check extrapolation, easing, Bézier samples, keyframes and motion.

- On Windows the compiler now retries temporary file cleanup for up to two seconds when an executable or library is still in use. Unresolved cleanup errors name the directory in a warning. Published applications and build outputs stay in place.

- [`fs.watch_paths`](docs/api/fs.md#fswatch_paths) now keeps nested shallow watches in either order. Previously, listing a parent first could hide edits inside its child directory. RustV now processes inotify events on Linux and Android, FSEvents on macOS and directory notifications on Windows, including names with unpaired UTF-16 surrogates. On BSD, kqueue can wake a RustV comparison of file metadata. Other targets poll for changes. A failed replacement keeps the previous watches active. Linux and Android skip symbolic links below each selected root. Installed SDK checks exercise both orders, streamed JSON and Unicode interpolation. `make check-standard` also runs the fallback watcher on Linux, Windows and macOS.

- The [language guide](docs/language.md#import-a-module-from-a-dependency) now includes both libraries, the manifest and expected output for same-named modules. The guide tests include the private-field helper and the two-package project.

- Compiler helpers reject stale byte and token ranges during scanning, signature parsing, recovery and borrowed reads. Missing declaration IDs trigger a full recheck, and unresolved or over-budget calls stay indirect. Parameter scanning stops if a default expression cursor moves backwards. Format digit parsing consumes long numbers without overflowing even at the maximum integer limit.

- The [AVR serial rate selector](docs/api/arduino.md#choose-a-board-and-pin) now checks the full divider range and applies the three percent error limit before rounding. At 16 MHz, rates from 238 through 244 baud now use divider 4095 at normal speed.

- [Lantern grid neighbors](docs/api/lantern.md#lanterngrid_neighbor) now return `none()` for incomplete rows. Moving east from the last cell of a partial row could return an index beyond the grid.

- [CSV writers](docs/api/csv.md) preserve a first field beginning with U+FEFF. The text and default byte encoders now quote it so the reader cannot mistake it for a file signature. Explicitly disabling quoting keeps the previous byte output.

- The portable SDK tests now check opaque Unix path bytes on filesystems that require valid UTF-8 names, including macOS volumes.

- An active [CLI argument](docs/api/cli.md#clirequires) now requires its dependency even when another switch conflicts with or overrides the dependency. Remove the requiring argument or supply its dependency without the conflicting switch.

- The playground checks its 128 KiB output limit before copying each part of a regex replacement, including the unchanged suffix.

- [Incremental checks](tests/contracts/compiler/snapshots.rv) discard incomplete body ranges and ignore stray closing braces in trait and implementation headers. [Declaration tests](tests/contracts/compiler/declarations.rv) check nested fields, incomplete variants and module visibility.
- [Method rendering](tests/contracts/compiler/dispatch.rv) keeps a saved receiver in scope even with no argument setup. The compiler skips widening for unknown integer widths and rejects missing target columns.
- [Expression rendering](tests/contracts/compiler/expressions.rv) now checks that every operation reads earlier operands exactly once and contributes to the final result. Literal tests check separator placement and overflow across bases 2, 8, 10 and 16.
- [Argument planning](tests/contracts/compiler/parameters.rv) rejects invalid or duplicate positions and checks missing arguments without allocating for an unverified parameter count. Closure rendering ignores stale hints when the number of inputs changes.
- The type checker treats out-of-range callback inputs, incomplete type argument tables and invalid type links as unknown. Looking up the largest integer index no longer overflows. [Solver tests](tests/contracts/compiler/solver.rv) check truncated nested arguments, deferred callback types and the 64-conflict limit.

- The compilers reject stale pattern positions and skip list and value transfer optimizations on incomplete input. Assignment lookahead checks its starting position. [Transfer tests](tests/contracts/compiler/transfers.rv) check nested returns, captures and writes through indexed places at the 64-token and 384-token scan limits. Constant folding skips invalid integer widths and values outside their declared range, including zero-width shifts.

- The playground now accepts a single [fill character](docs/language.md#put-values-into-text) before an alignment marker, including emoji. For example, `f"{42:🌱>4}"` produces `🌱🌱42` on every target.

- An incomplete array type with an interpolated length now reports the invalid length at the same token in every compiler stage.

- [Filesystem globs and argument expansion](docs/contract-tests.md#check-glob-prefixes) return no matches for a stale root prefix past the end of the pattern or inside a UTF-8 character. These offsets previously could return the root or stop at a failed slice.

- [`http.link`](docs/api/http.md#httplink) ignores relation names inside quoted titles, so a semicolon in a title can no longer misdirect pagination.

- The optional [HTTP client](docs/portable-sdk.md#add-the-http-client) shares the SDK's runtime on macOS. This fixes a panic on the first download in development kits with ZIP support.

- When a string ends before its closing quote, all three compiler stages report the first bad escape at the string’s source location. Later stages use RustV to decode ASCII and Unicode escapes in strings, byte literals and interpolated text.

- The [gzip reader](docs/api/gzip.md) again enforces the 65,535-byte limits on filenames and comments. Errors distinguish truncated input, malformed headers and checksum failures. An invalid DEFLATE distance now returns `corrupt deflate stream` immediately. Check the error result if you previously matched a later checksum or end-of-file error.

- Named functions that take callbacks now work as arguments to other [higher-order functions](docs/language.md#function-values). This includes local generic functions and standard operations such as `seq.map` in native programs, embedded modules and compiled WebAssembly.

- [CSV byte-row diagnostics](docs/api/csv.md#csvdecode_rows) now count line feeds inside fields even when a custom byte terminates each record.

- On Unix, [`fs.copy_tree`](docs/api/fs.md#fscopy_tree) rejects a final source symlink even when its path ends in slashes.

- `make check-bootstrap` runs the [scheduler example](docs/api/test.md#control-a-scheduler-clock) with its documented `--virtual-time` flag. Ordinary fixture tests and benchmarks still use the real clock.

- Multi-file code generation skips empty Rust import groups for source files containing only host declarations. The web module inventory test now distinguishes the internal runner from standard imports.

- The incremental SDK build test now isolates the graph module even when new RustV sources join the SDK.

- The bootstrap accepts typed empty arrays such as `array<result<int, text>>[]` as default arguments. The compiler and editor now use RustV to find parameter names, skip defaults and identify generic length arguments.

- Generated Rust libraries restrict private fields and the corresponding record constructors to their own crate. Rust callers in a different crate must use a public factory. Public records without private fields retain their existing constructors.

- The offline SDK tests verify the native refusal code on loopback and independently confirm timeouts on hosts that drop connection attempts.

- Compiled web checks now accept the three `io` terminal queries. Browser streams report that they are redirected.

- Restore staging of optional SDK components on clean build hosts. The archive checks now exercise staging, pin installation and checksum generation together.
- [Native dependency packs](docs/native-projects.md#reuse-compiled-dependencies) now work with Python 3.9 and 3.10 using the SDK’s existing TOML parser. Update `rustv-import` and `native_pack.py` together. Python 3.11 and later still use `tomllib`.
  Switching interpreters preserves generated manifest ordering, including
  manifests embedded in a binary.

- Bundled cross-builds select the matching prebuilt linker and runtime automatically. Rebuild and re-export prebuilt Windows GNU targets for compatibility with newer MinGW `nanosleep64` references.

- Cached portable builds keep identical executables and their timestamps in place, including programs built together. Prebuilt Windows GNU links omit the current time. Edits to runtime source locations still refresh the executable.

- New prebuilt Windows GNU runtimes include the synchronization imports requested by Rust 1.100.1. Regenerate and re-export the target if a build reports a missing `-lsynchronization` library.

- Cargo-backed builds and lockfile generation now agree on local dependency paths, Cargo configuration and workspace membership when staging standalone projects in temporary directories. This covers hidden directories, non-UTF-8 project names on Unix and relative `TMPDIR` paths.
- Lockfile publication checks for concurrent edits and avoids stale temporary names. It supports cross-filesystem staging and exclusive creation on supported filesystems without hard links, including Linux musl builds without a libc `renameat2` symbol.

### Removed

- Removed a generated example executable and a compiler crash report from the source checkout. Git ignores future copies at the repository root.

## [0.0.9](https://github.com/ktheindifferent/RustV/releases/tag/v0.0.9) — 2026-12-21

### Security

- The Unix installer ignores curl's user configuration and inherited tar options when downloading and extracting release files, preserving its HTTPS and TLS checks and preventing extraction options from changing the install.
- Updated the XML parser, Arrow and Parquet libraries, Zstandard bindings, and Gitbox compatibility dependencies to versions addressing published RustSec advisories. The bundled Lantern engine also uses a patched JSON dependency. PNG and EXR updates remove the unmaintained Adler crate. Update your SDK and rebuild affected programs; Parquet files now identify the newer writer version.
- The full Linux SDK refreshes and upgrades its Debian runtime when built, instead of reusing cached packages with available security updates.

### Changed

- Portable SDK builds use Rust and Cargo 1.100.1.

### Fixed

- Optimized portable macOS builds can find the bundled LLVM library when stripping debug information.

## [0.0.8](https://github.com/ktheindifferent/RustV/releases/tag/v0.0.8) — 2026-12-18

### Security

- The identifier generator now uses `cuid` 2.0.4, removing the dependency on [`failure`](https://rustsec.org/advisories/RUSTSEC-2019-0036.html). Existing calls to `ids.cuid1()?` and `ids.cuid2()` keep their return types.
- Native and browser QR readers now use `rqrr` 0.11.0 and [`lru` 0.18.5](https://rustsec.org/advisories/RUSTSEC-2026-0002.html). Update your SDK and rebuild programs that use these libraries. The offline source mirror includes the new versions.

### Added

- Run [`rustv1 project prepare` and `project build --pack`](docs/native-projects.md#reuse-compiled-dependencies) to reuse precompiled libraries, build dependencies and host proc macros with an empty Cargo home. Use a separate preparation cache to share dependencies across multiple packs. Local build scripts retain direct dependency settings, Windows import libraries, archives, headers and JSON file lists when the pack moves. Native system search paths can move with the target's pkg-config sysroot. Repeat builds can reuse verified files on filesystems with precise POSIX change times. The `--bundled` option selects Cargo and Rust by absolute path on all hosts and finds LLVM for debug symbol stripping on macOS.

### Changed

- The [Zig setup adapters](docs/portable-sdk.md) now select a matching archive indexer for target C libraries. This prevents the host's `ranlib` from rewriting a Linux archive in Apple format during cross-compilation. Packs that link with Zig retain the compiler, archiver and indexer adapters when moved.

- [Native project conversion](docs/native-projects.md#import-and-verify) can translate independent modules concurrently, with up to four workers by default. Set `RUSTV_PROJECT_JOBS=1` for serial conversion. Imports reuse parsed syntax for unchanged text during the round-trip check. Failed modules retain path-ordered diagnostics.

### Fixed

- Reading a byte from a list of text values now compiles on Rust 1.94, including when building the RustV scanner from source. The generated read still borrows the selected string.

- Short Cargo diagnostics now point to the original RustV lines when the temporary project directory is reached through a symlink, including the macOS system temporary folder.

## [0.0.7](https://github.com/ktheindifferent/RustV/releases/tag/v0.0.7) — 2026-12-18

This release includes the 0.0.5 and 0.0.6 development snapshots documented below. When upgrading from 0.0.4, review the language changes in all three sections and install a matching Lantern component if you use native windows or compiled WebAssembly.

### Added

- [API guide checks](docs/README.md#maintain-the-guides) can compare generated modules, host callbacks, C headers and slice bindings across all three compiler stages. Use `python3 tests/docs_api.py --from-source --stages` to include full type checks for SDK and Rust imports.

- Cross-target checks now compare fixed-width arithmetic, hashed collection order, bit sets, rings, binary reads and error propagation with an independent model. A streaming decoder feeds fixed-size records through a generic trait into a hash map and checks captured values on both exit paths. A failing program also checks deferred cleanup and how each target reports the error.

- Use `task.pool` to reuse native workers across calls. `task.scope` accepts bounded submissions through `task.fork`, returns values in submission order and stops siblings on failure. New `std parallel` operators map and filter lazy inputs in pool-sized batches, visit fallible items and reduce adjacent pairs in order.

- Native `std streams` exposes RustV `Reader` and `Writer` traits, memory and file adapters, buffering, exact reads and resumable transfers. Implement either trait on a local record. `io.flush` sends pending bytes through while leaving staged files open for an explicit commit.

- [`std algorithms`](docs/api/algorithms.md) adds key-based binary search, overlapping pattern matches, stable radix sorting, rank selection and checked counts. Combinations, permutations, products and subsets can be consumed lazily with `std iter`.

- Shared [UTF-8 views](docs/api/text.md#share-a-slice-of-text) and [text builders](docs/api/text.md#reuse-a-text-builder) support checked subranges and snapshot-preserving edits. `std unicode` adds [UTF-16 conversion](docs/api/unicode.md#convert-utf-16-positions) and shared slices for words, graphemes and column fitting.

- [Typed layouts](docs/api/binary.md#describe-a-fixed-record) in `std binary` compose integers, floats and byte fields into lists, tuples and application records. Incremental decoders accept arbitrary chunk boundaries and preserve completed values and absolute error offsets.

- New [`std numeric`](docs/api/numeric.md) provides double-precision complex arithmetic, polynomial operations and root finding, fixed quadrature rules and adaptive Simpson integration with an evaluation limit. RustV library callbacks declared `mut fn` can record state across samples.

- [Hash maps and sets](docs/api/collections.md#keep-keys-in-insertion-order) in `std collections` preserve insertion order, handle collisions by equality, and automatically reclaim vacant rows. Keys can be generic records or enums with `hash`.

- The [`hash` bound](docs/language.md#hashable-keys) and `hash struct` or `hash enum` enable equality and process-local `hash_code` on structural keys. `hash` is now reserved as a trait name. Rename a custom trait of that name before upgrading.

- Ring buffers and packed bitsets in [`std collections`](docs/api/collections.md#keep-the-newest-samples) support bounded history, resize, eviction, checked flag updates and word-wide set operations. Saved snapshots preserve their previous contents.

- Closure parameters can take explicit or partial types like `|row: Row, cell: Cell<_>|`. Later calls can infer record fields and method receivers inside stored closures and nested generic callbacks. Native and standalone output use the same inferred inputs as the source checker.

- `defer` schedules an expression or block on normal scope exit, including early returns, loop transfers and `?`. Values are captured at registration. Native cleanup can suspend and join spawned tasks.

- Traits can declare [associated types](docs/language.md#associated-types) with bounds. Use `Self::Item` in methods, `T::Item` in generic code and `Source<Item = text>` to constrain a call.

- Generic traits accept type arguments in implementations and bounds. RustV checks method signatures after substitution and infers output types through nested generic calls, including default methods.

- Generic functions, methods, records, enums and implementations accept trailing `where` clauses. Bounds combine with inline declarations and participate in editor method lookup.

- Fixed-size `array<T, N>` values support constant lengths, repeated and explicit literals, iteration, checked indexed writes and nested arrays. Use `array_len`, `array_get` and `array_to_list` for inspection, optional reads and growable copies. Explicit calls and function values accept a constant length or `_` as their second argument, as in `array_len::<u8, 4>`. The [sensor example](examples/sensor_peaks.rv) compares signed and unsigned readings with one generic method.

- [Fixed-width integers](docs/language.md#fixed-width-integers) include `u8`, `u16`, `u32`, `i8`, `i16` and `i32`. Use suffixes such as `255u8` or `-2i16` in constants, ranges and patterns. Shifts and bit formatting use the operand width. Checked conversions such as [`to_u8`](docs/api/core.md#convert-fixed-width-integers) return an option. Generic integer math and C exports support each width.

- The [source checker](docs/toolchain.md#read-source-diagnostics-as-json) recovers from independent statement errors within and across functions. It suggests a missing initializer, a mutable declaration or a statement terminator. The editor and `rustv fix` can insert a missing semicolon before a new statement.

- [Compiler profiling](docs/toolchain.md#profile-translation) and [native program benchmarks](docs/toolchain.md#measure-heap-use-in-native-programs) report allocations, total allocated bytes and peak live bytes. Compare drivers on the same inputs and keep DHAT reports for individual allocation sites. Linux hosts with access to `perf` can also measure user instructions. Both tools reject partial or duplicate counts. Translation benchmarks require fresh output for every sample. `tools/compare_frontend.py` checks input and output hashes across runs and summarizes timing ranges, profiles and editor latency. [Save an editor workload](docs/toolchain.md#replay-editor-changes) with `tools/bench_edits.py --emit-stream` to profile the same requests across compilers.

### Changed

- A trait with a direct or inherited `send` bound guarantees that its native methods can move between threads while suspended. This allows stored closures to call them through a generic receiver. If an implementation holds a non-sendable generic argument across a call, add `send` to that argument's type bound or finish using it before the call.

- The release overview and capabilities guide link to the new language and library features. The [Linux benchmarks](PROJECT-CONTEXT/development.md#measurements-against-006) measured 31.43% less combined frontend time and 50.03% fewer compiler allocations across four workloads against the untagged 0.0.6 snapshot. Editor diagnostics arrived within 41 ms for all 468 measured edits.

- Portable SDK installation tests now run the native cross-target model and cleanup error check from outside the source tree. [All six hosts](https://github.com/ktheindifferent/RustV/actions/runs/49796226891) passed the offline upgrade from 0.0.4 and matched the expected output of 71 programs on native and compiled WebAssembly targets.

- Type checking now shares one table of type arguments between RustV and the compiler driver. Common signatures use stack storage while resolving their children, reducing allocations for generic calls and long chains of inferred variables.

- RustV now emits both single and chained operators into one reusable output buffer. Statement parsing avoids extra token copies. The scanner checks ASCII punctuation directly and stores each token span in two words, reducing temporary memory use.

- The frontend benchmark interleaves all workloads in each round, rotates the driver order per case and checks each translation against its own warmup. This makes repeated comparisons less sensitive to changes in CPU speed.

- Expression parsing borrows names and numeric tokens, reuses local binding lookups and passes the decoded operator to RustV for precedence. This removes temporary text allocations from the checking and translation paths.

- The compiler can reuse an owned collection in updates with `()` arguments and transfer a record field on its final read in a returned call. Repeated reads, captured values and conditional exits keep their snapshots.

- Typed calls avoid a fallible conversion when an integer input’s entire range fits the destination. The prelude returns the same option and evaluates the source once. Narrowing, generic conversion and user-defined functions keep their usual behavior.

- Repeated signatures share parameter labels and rendered declarations within a source file. Generic bounds, method receivers, argument slots and diagnostic locations are still checked for each declaration.

- `text_append` can borrow text directly from a separate list with a simple index. It preserves snapshot semantics for shared destinations and effectful index expressions. The compiler uses this when emitting expressions.

- Native and standalone compilation fold unsigned integer and boolean expressions after checking their types. They preserve operand widths, masked shifts, error cases, evaluation order and calls with side effects. Long infix expressions use an iterative instruction schedule.

- Functions with matching parameter and result declarations share immutable type information. Related diagnostics still point to each called function.

- The compiler shares local names and type information across nested scopes. Flat generic aliases and shallow type checks take a shorter path while recursive and shared types keep their expansion limits.

- Parsing repeated function signatures reuses syntax within one file. The scanner collects tokens in local storage, and comparisons such as `items[i] == name` avoid copying the name when both operands are simple reads.

- The checker and emitter share [typed instructions](PROJECT-CONTEXT/architecture.md#typed-instructions) for operators and writes. Local assignments avoid temporary expression strings and preserve snapshots when values are shared.

- [Incremental checks](docs/toolchain.md#watch-for-changes) in the editor and `rustv watch check --fast` follow direct and indirect references to top-level functions, constant values and type aliases, including fixed array lengths imported across files. Unrelated bodies can stay cached after a rename or a change to a parameter, result, visibility or default argument. The checker indexes identifiers once per file revision and ignores matches in comments and literal text. The editor checks an isolated edit after 8 ms, coalesces bursts and counts time already spent waiting on a previous check.

- The compiler, project tool and one-line installers now use 0.0.7. The [offline installation instructions](README.md#install-rustv-offline) link to the matching SDKs and checksums.

### Fixed

- The [HTTP example](examples/server.rv) uses `sdk local_http`, included in the portable kits. Use the printed loopback URL in place of the prototype's fixed port 8080. The server exits after one GET or HEAD request. The [byte viewer](examples/byte_view.rv) now rejects lengths outside 1–256 with status 2 before opening a file or consuming input.

- Linux SDK builds use a stable source path for the generated Lantern interface. Rebuilding the interface in a new temporary directory preserves its library and metadata checksums in `sdk.version`.

- `rustv check --fast` now reports `mut` in a type position, including nested callback types and explicit type arguments. A leading `mut` still marks a writable parameter or callback.

- The [Linux SDK checker](docs/README.md#run-lessons-from-an-installation) stages each program’s declared assets in a fresh project directory. The station-sign example can read its greeting fixture during `--all-lessons` and the default package check.

- The offline manual tests check exactly which `option` and `result` calls the interpreter can run and exercise explicit generic calls there. The [stored function](docs/language.md#function-values) check runs on native, synchronous and compiled WebAssembly targets, which support saving a generic function for later use.

- `numeric.quadratic` keeps finite roots when an intermediate ratio would overflow. Near a repeated root it distinguishes real and complex pairs even when the products in the discriminant round to the same value.

- The [language guide](docs/language.md) uses a valid function name in the `where` example and type-first parameters in the associated type example. `make check-language` now checks complete guide programs across all stages and compares native output with the guide.

- Checks and editor fixes recognize missing semicolons before `defer`, `spawn`, `loop`, `break` and `continue`. A completed loop or cleanup block no longer hides independent errors after a broken initializer.

- The standalone symbol index check now includes its generic header parser and covers nested function types in a qualified trait implementation, including incomplete headers.

- Constructors such as `streams.Memory(offset: 1, data: bytes)` accept the parameter names from the API reference and evaluate arguments in written order. The generated signature tests cover stream bounds, array lengths and calls with reordered arguments.

- The HTML manual builds with the new collection extensions. Their native examples and signatures remain in the reference while the example runner loads the collection operations it supports.

- Unknown types in record constructors, enum variants and matching patterns now produce `E0412` at the type name. The editor offers a replacement when one declared type of the right kind is the closest match.

- The checker rejects method calls on unrelated receivers even when a trait or another record has a matching name. Calls inside an inferred closure use the receiver's visibility, argument types and result type.

- Calling a trait method on a generic record field reached through `?` now preserves the inferred receiver type even when a concrete implementation overrides the default.

- Malformed array lengths produce matching diagnostic spans in all compiler stages. The differential test suite now mutates declaration headers, trait arguments, bounds and array lengths. `make check-bootstrap` also checks distinct accepted cases with the native backend to catch errors shared by all three stages.

- Named scalar constants carry their type into generic calls and record initializers, including calls to `to_int` and `to_i64`.

- The compiler stages agree on unexpected Unicode characters and stop at the offending token in malformed parameter defaults. [Randomized checks](PROJECT-CONTEXT/verification.md#007-development-checks) compared acceptance, diagnostics and source spans across 200,000 cases. The native checker verified each distinct accepted input. Editor tests alternate generated programs and declarations, comparing text and JSON diagnostics with fresh checks after every revision.

## 0.0.6-dev — development snapshot (unreleased)

This series adds standalone source checks, inherited trait methods and 214 calls to the [API catalog](bootstrap/lsp/catalog.api) since the 0.0.5 development snapshot. See [development status](PROJECT-CONTEXT/development.md) for measurements and SDK checks. This snapshot shipped as part of 0.0.7.

### Added

- [Supertraits](docs/language.md#supertraits) let a trait require other traits and built-in bounds. For example, `trait Scored: Priced + ord` gives a generic `T: Scored` the methods of `Priced` and a total order. RustV checks parent implementations, reports inheritance cycles and follows inherited methods in the editor. Quick fixes drop weaker bounds and avoid proposals that would be impossible to satisfy.

- All 56 [sequence operations](docs/api/seq.md) accept explicit and partially inferred type arguments. Use `seq.unique::<int>([])` to type an empty input or store `seq.map::<int, text>`. The compiler checks ordering and equality bounds at the call or reference.

- [Function values](docs/language.md#function-values) can refer to core and standard library functions. Store `int_text`, give `math.saturating_add` a function type, or pass `math.count_ones::<i64>` as a callback. User functions also accept explicit type arguments without a call. A stored function can pass callbacks through grid, iterator and I/O helpers, use one in a loop or forward it to more than one operation.

- [Integer math](docs/api/math.md#choose-an-overflow-policy) adds 20 operations for `int`, `i64` and `T: integer`. Choose saturation or a wrapping result with an overflow flag, divide safely, measure unsigned distance, check shifts, rotate and count bits. Checked and wrapping addition, subtraction, multiplication and `swap_bytes64` also accept both types. These operations work in freestanding libraries.

- Editor [quick fixes](docs/toolchain.md#editor-support) can add or strengthen missing generic bounds on functions, methods and enclosing implementations. Only the current compiler report can offer an edit. The command-line fixer leaves generic declarations unchanged.

- [`rustv --modules`](docs/cli.md#list-available-imports) lists synchronous imports with `--sync`, compiled WebAssembly imports with `--web` and all three target lists with `--json`. Unsupported embedded imports now name the failing module and point to the list.

- [Numeric generic bounds](docs/language.md#generic-constraints) let one function work with integer masks and ranges (`T: integer`), negation (`T: signed`) or decimal precision (`T: float`). These names are now reserved for built-in bounds. Rename any user trait that used one of them.

- [`std binary`](docs/api/binary.md) reads and writes fixed-width integers in either byte order, unsigned LEB128, signed ZigZag integers and length-prefixed records. Bounded sections share the original buffer. Decode errors identify the failing byte offset.

- [Compound bit assignments](docs/language.md#integer-bits-and-precedence) update mutable integers, fields, list elements and individual bytes with `&=`, `|=`, `^=`, `<<=` and `>>=`. Shifts use the low six bits of the count.

- [`text_byte_at(input, index)`](docs/api/core.md#text_byte_at) reads one UTF-8 byte without creating a separate byte buffer. Out-of-range indices return 256, just like `byte_at`. The compiler now uses the same function to classify tokens.

- [Ordered records and enums](docs/language.md#ordered-records-and-enums) support sorting, comparisons, map keys, sets and graph nodes. Use `ord struct` or `ord enum` to compare fields and variants in declaration order. Add `copy` for copyable values. [Grid cells](docs/api/grid.md), map tiles, spans, coverage bands, Lantern grid points and mesh triangles now work as ordered keys. The compiler also checks equality and ordering on imported RustV records.

- [Typed host functions](docs/embedded.md#typed-host-functions) let embedded RustV modules declare a Rust implementation with `host fn`. Fast library checks validate calls before linking. The compiler checks the Rust implementation when the host builds. The statistics module now passes a standalone source check.

- RustV checks [standard and Lantern type names](docs/language.md#library-types) and their argument counts during fast checks. Editor completion lists type parameters, bounds and defaults. Hovering over a type shows its fields even when the constructor has the same name.

- Ten [rolling statistics](docs/api/stats.md#measure-variation-in-a-moving-window) operations in RustV compute bounds, population summaries, spread, medians and percentiles. Numerical statistics run in synchronous hosts, native programs and compiled WebAssembly. CSV byte tables use the native runtime.

- A [RustV, Rust and C comparison](docs/capabilities.md) lists target limits, groups the standard modules by task and compares native instruction counts across five verified workloads. The measurements include the latest list and counter optimizations.

- [`box<T>`](docs/api/core.md#store-one-recursive-child) supports recursive records and enums with a fixed number of children. `box(value)` shares immutable storage and `unbox(link)` returns the contained value. Typed JSON uses the inner representation.

- [`rustv check --fast --json`](docs/toolchain.md#read-source-diagnostics-as-json) returns source ranges, error codes, help and related declarations. The editor links argument errors to the function definition and highlights numeric literals with their original spelling.

- [`rustv types`](docs/toolchain.md#inspect-inferred-types) reports inferred local types as text or JSON without a native build. Editor inlay hints and hover use the same compiler results, including types inferred from later calls and unsaved files.

- [Native workspaces](docs/toolchain.md#work-with-several-packages) run checks, tests and lock updates across packages. Use `--workspace` with `--package NAME` to select a member. `rustv tree` prints local dependencies in text or JSON.

- The new [ranges module](docs/api/ranges.md) provides 34 operations in RustV for half-open spans. Combine selections, find gaps, measure simultaneous use, schedule requests and look up positions in a sparse selection.

- [Scoped readers and writers](docs/api/io.md#publish-validated-output) close on return, expire aliases and discard staged output when a callback fails. The native `io` module adds 22 calls, including bounded records, [typed JSON Lines](docs/api/io.md#stream-typed-json-lines), byte offsets and streaming folds in RustV.

- Use [named arguments](docs/language.md#named-arguments) in standard module calls, including callbacks and explicit generic calls. The compiler evaluates values in written order. Signature help and completion use the library's parameter names.

- [Graph analysis](docs/api/graph.md#schedule-dependencies) adds 23 RustV operations. Schedule independent tasks together, find a concrete cycle, keep the longest dependency chain, remove redundant links and search from several starting points.

- The [option](docs/api/option.md#locate-gaps-in-a-batch) and [result](docs/api/result.md#report-every-invalid-row) modules gain 31 operations in RustV. Track missing values, validate every row with its index, or use [`result.using`](docs/api/result.md#release-a-resource-on-either-outcome) to clean up a resource and keep both errors if the work and cleanup fail.

- [Explicit type arguments](docs/language.md#explicit-type-arguments) now work on generic RustV library functions and constructors such as `graph.directed::<text>([])`. Mixed placeholders use each declaration’s actual parameter order, including iterators with multiple element types. Built-in functions such as `list_first::<int>([])` and `map_get::<text, _>(scores, name)` accept explicit arguments too.

- [Structured errors](docs/api/error.md#follow-an-error-through-a-program) keep a cause chain, codes and locations. `error.trace` adds the RustV file, line and column to a failure. `error.here()` returns the current location. The same operations work in native applications, synchronous modules and compiled WebAssembly.

- [`make bench-native`](docs/toolchain.md#native-execution-speed) compares five optimized RustV, Rust and C workloads with verified outputs and optional measurements from another RustV compiler.

- The [iterator library](docs/api/iter.md#stop-a-pipeline-at-the-first-error) gains 35 operations in RustV. Build streams from successive values, work with overlapping windows, combine unequal inputs and stop at the first typed error. `split_at` returns the prefix and the remaining stream without reading ahead.

- [User-defined iterables](docs/language.md#iterate-over-your-own-types) work in loops and comprehensions. Give a record, enum or trait an `iter(self)` method that returns a collection, view or lazy iterator.

- [`rustv watch check --fast`](docs/toolchain.md#watch-for-changes) and live editor diagnostics reuse unchanged function bodies across edits. A change to the project’s declarations rechecks all callers. Run `rustv check` for additional native diagnostics.

- [Default trait methods](docs/language.md#default-trait-methods) can call required methods and return `Self`. Implementations can inherit or override them. The editor follows inherited methods to their definitions.

- [Associated functions](docs/language.md#associated-functions-and-constructors) let a record or enum define named constructors such as `Player.new("Kal")`. Use `Self.new` within the implementation. Type parameters, defaults, named arguments and visibility follow the same rules as methods.

- [`rustv check --fast`](docs/toolchain.md#check-rustv-without-a-rust-compiler) checks applications and libraries without starting rustc or Cargo. It supports multiple files, local modules, project discovery and dependency locks. Full checks still verify native code and host-specific types.

- RustV checks [generic bounds](docs/language.md#generic-constraints) on inferred and explicit arguments before calling Rust. Errors point to calls, constructors and enum variants, including through aliases and across local modules.

### Changed

- A fresh list built with `push` can stay in local storage until it leaves its block. List comprehensions also share the result only when complete. Indexed reads still check bounds. A snapshot, callback capture or write through a subscript keeps the usual copy-on-write storage.

- Ordinary calls to `int_text`, `i64_text`, `parse_int` and `parse_i64` avoid creating a future. Parsing can borrow text from a variable or field. Stored versions of the same functions keep their calling convention. A conditional integer update such as `if keep { count += 1; }` can select the increment or zero while preserving checked arithmetic.

- The [asynchronous Rust interface](docs/embedded.md#typed-host-functions) now uses `RvFunction` for stored functions and `RvAction` for mutable callback parameters. Regenerate modules with the matching SDK. Rust callers can pass `RvDirect(async |(n,)| n + 1)` for a one-argument mutable callback. Synchronous hosts keep `FnMut`.

- [Short native commands](docs/toolchain.md#startup-for-short-commands) can start without a pool of scheduler threads. Programs using only the core and synchronous module set write console output directly when there is no `spawn`. Timers and blocking I/O still work. Run `make bench-startup` to measure fresh processes. Linux users with access to `perf` can add `--instructions` to the [native benchmark](docs/toolchain.md#native-execution-speed) for an instruction count. [Measured results](docs/capabilities.md#measure-the-cost)

- Installed SDK verification exercises [structured source diagnostics](docs/toolchain.md#read-source-diagnostics-as-json), inference errors, transfers of local values, indexed reads, integer math, function values, supertraits and standalone commands on each supported host. Linux packagers can set `TMPDIR` to unpack and test an archive on a separate volume.

- [Deques and priority queues](docs/api/collections.md) can reuse unshared storage for insertion, removal and bounded histories. Rotation now moves a single suffix. The split between `left` and `right` can change. Use `collections.values` for the logical order. `make bench-updates` includes both queue workloads. [Measurements and controls](PROJECT-CONTEXT/development.md#queue-measurements-on-2026-12-15)

- Reading `rows[i].field` can copy just the selected field. Simple indexed reads in text, byte, collection and JSON operations can borrow the input. Computed arguments still see their original snapshots. Use the `fields` case in [the native benchmark](docs/toolchain.md#native-execution-speed) to measure direct reads.

- Embedded RustV modules now pick up dependencies directly from their source imports. A shared dependency is emitted once, regardless of import order.

- The compiler avoids temporary lists for expressions with a single operator and for simple pairs inside longer expressions. The three stages check precedence and grouping against 1,694 integer and boolean expressions.

- Missing-bound suggestions preserve unrelated constraints and remove weaker ones. For example, a comparison on `T: eq` suggests `T: ord`. Editor completions omit implied and incompatible bounds, including inside `impl` blocks. RustV now suggests corrections for misspelled bounds and trait names when it finds a single closest match that fits the other bounds.

- Compiler startup does less work for short programs. The first library call looks up only the signatures, argument labels and record fields it needs. Compare five small programs in fresh compiler processes with [the startup benchmark](docs/toolchain.md#compile-speed).

- Type inference balances links between unresolved variables and shares type arguments with the solver. The compiler also builds generic signatures with fewer temporary strings. `tools/bench_frontend.py --links 4000` measures how quickly a late annotation or assignment resolves a group of related types.

- Simple updates such as `rows = append(rows, item);` can reuse storage across helper calls, callbacks and methods. A function returning a call, tuple or constructor can also pass on the last use of each local, including nested enums and sums. Initializers and operations such as `push(buffer, item);` can also take ownership of a local at its last use. Saved snapshots still see their original values. `make bench-updates` measures these patterns.

- Standalone checks now report `E0282` when a value or generic call still needs type information after all uses are known. Annotate empty values such as `let rows: list<int> = [];` or specify an argument such as `none::<text>()`.

- Calls through small, non-suspending scalar functions can run directly while callbacks and `spawn` retain the async interface. [Native benchmark comparisons](docs/toolchain.md#native-execution-speed) report the median change within rounds and how often the current compiler was faster.

- Built-in type names are reserved for record and enum declarations as well as aliases. Rename a conflicting declaration, for example from `struct list` to `struct Items`. The checker also diagnoses invalid field reads on built-in values and enums.

- Rebuilding the compiler preserves generated SDK files when their contents match. Frontend changes that leave library code unchanged now skip the Cargo SDK rebuild. A failed translation leaves the last successful file in place.

- The compiler derives standard callback positions and argument counts from the signature table it shares with the editor. It checks mutable retry callback payloads as well as read-only callbacks.

- Text and byte lengths, prefixes, suffixes and simple text predicates read inputs directly. Matching literal text against a local or field also avoids a copy when there are no guards or captures. A short block that only reads fields of one indexed list entry can borrow it. Mutations, returned records and closures still get independent snapshots.

- Optimized and debug native builds avoid a heap allocation when awaiting small helpers with grouped expressions and short chains of direct calls. Recursive, indirect and large calls retain indirection.

- The source compiler and Cargo project tool identify this development series as 0.0.6-dev. Pre-1.0 language and library interfaces can change between versions.

### Fixed

- [Project API references](docs/toolchain.md#generate-a-project-api-reference) list types that use empty trait implementations, including those that inherit every method. HTML links types, traits and their direct dependents. JSON exposes the same relationships as optional arrays of qualified names.

- [Mutable callbacks](docs/language.md#mutable-callbacks) work through stored functions, nested calls, named arguments and suspended tasks. A callback can advance its caller's counter repeatedly. Two callbacks can read the same counter if neither writes it.

- The [line coverage](docs/toolchain.md#measure-line-coverage) test checks all 32 task results in any completion order. A job finishing early could previously fail the compiler checks.

- RustV points to the semicolon discarding a matching [block result](docs/language.md#return-a-blocks-value) and offers to remove it in the editor. Inference errors name a local when annotating it would resolve the missing type. The compiler suggests `?` for a matching result value and skips that hint for a collection of results.

- The offline manual builds again with ordered grid and map records. The [UTF-8 byte reference](docs/api/core.md#inspect-the-utf-8-bytes-of-text) now includes a checked example.

- Numeric updates such as `total -= none()?` now infer the missing payload type from the destination. Propagating an empty option skips the update.

- Inference now follows `await_rust` into [SDK package results](docs/toolchain.md#precompiled-sdk-packages). This fixes spurious `E0282` errors on directory entries, metrics and database rows. Fast checks, type reports and editor diagnostics work on all twelve documented packages without installing them. Package calls accept named arguments.

- RustV checks [type arguments](docs/language.md#generic-constraints) against declared bounds even without a constructor call. Missing bounds now point to the type argument in signatures, fields, implementations and nested aliases. Add `K: ord` when declaring a generic key for a map, map view or set.
- The compiler and editor resolve both `engine` and `lantern` with `use lantern engine;`. RustV reports a missing import on Lantern type paths and checks the type names of native views in embedded modules.

- Running statistics preserve the variation between adjacent large readings and handle finite variances whose intermediate sums of squares overflow. Count overflow is checked at 64 bits on every target.

- The checker now accepts generic calls with deeply shared aliases and catches mismatches past the first 1,024 comparisons. Long types can no longer suppress errors when they exceed the display limit. Impossible inferred types and excessive alias expansion get explicit diagnostics.

- `check --fast` reports invalid comparisons inside containers and identifies the element that lacks equality or ordering. A comparison against literal `none()` still works for every payload type.

- `sorted_by` and `sorted_with` check the item, callback, optional limit and return types before native compilation. Both accept explicit type arguments. The checker also understands aliased Lantern imports and the default text payload of task channels.

- RustV reports [recursive data](docs/language.md#recursive-data) that would occupy infinite space, including cycles through aliases and generic wrappers. It points to the declaration and prints the cycle. Type parameters used only to refer back to the same type also get a source diagnostic.

- The [source checker](docs/language.md#return-a-blocks-value) now catches blocks that can finish without their promised value, loop bodies that implicitly yield a value, and `let … else` blocks that can continue. A diverging branch can still stand in for any result type.

- The source checker retains the types of opaque library handles inside results, generic arguments and callbacks. It distinguishes file readers from writers and checks channel payloads without a host compiler.

- The HTML reference recognizes nested collection constructors and skips container types inside a generic call. Native examples can now show their verified program output in both HTML manuals.

- A `json sparse struct` now satisfies the `json` bound, including when nested inside a generic record in another source file. The checker still validates the types of generic fields.

- Standalone checks now diagnose misspelled fields and type mismatches in nested library and Lantern records. Calls into RustV library modules preserve their declared generic bounds and parameter order, even through import aliases.

- RustV checks generic function and method bodies against their declared parameters, even when unused. It diagnoses concrete defaults and return values that cannot work for every caller, mixed-up parameters and missing bounds on forwarded calls.

- The offline manual builds again with the stack and multimap reference. The three examples now show their expected output.

- Generic method calls preserve the receiver’s type arguments through callbacks, field reads and methods returning `Self`. RustV checks the types and generic bounds of trait methods at their implementation, including when the trait is declared later.

- RustV follows generic fields through long chains of indexes, tuple fields and other projections. It also checks reads inside a stored callback when a later call determines its input type.

## 0.0.5-dev — development snapshot (unreleased)

### Added

#### Language and type checking

- [Methods](docs/language.md#methods-on-records-and-enums) on records and enums support value receivers, generic types, named arguments and chaining. The language server shows method signatures, completions, references and definitions.
- [Default arguments](docs/language.md#default-arguments) can use earlier parameters and calls in the declaring module. Supply overrides by name or position. Signature help and navigation follow parameter names through default expressions.
- [Function values](docs/language.md#function-values) can be named, passed, returned, stored in records or lists and called later. Closures keep read-only snapshots. Local expressions such as `|n| n + 1` infer the operand type from the addition. The compiler and editor check callback inputs, results and argument counts through aliases, generic calls, fields and list indexes.
- [User-defined bounds](docs/language.md#user-defined-bounds) let generic functions, records and enums require traits. Implement methods with `impl Trait for Type` and refer to the implementing type with `Self`. The editor suggests trait names and their methods.
- [Nested match checks](docs/language.md#missing-combinations) point to a specific uncovered pattern in tuples, records and variants before native code generation. RustV can now prove more matches over list lengths and captured fields complete.
- [Format fields](docs/language.md#signs-prefixes-and-percentages) support signed decimal values (`+05`), base prefixes (`#06x`), percentages (`.1%`) and a custom alignment fill (`·^8`). The compiler checks the format syntax in RustV. The CLI and editor report incompatible field types together before native compilation.
- [Type checks before code generation](docs/language.md#read-a-compiler-error) cover calls, returns, defaults, annotations, assignments, operators, conditions, `if` and `match` branches and collection literals, even in unused code. The CLI, editor, `emit-module` and `emit-sync` share the checks. Diagnostics pinpoint map keys, values, spreads and arguments inside nested record constructors.
- [Type inference](docs/language.md#partial-type-inference) follows aliases, record and tuple fields, nested indexes, slices and `?` through generic calls. Field checks also follow inferred callback parameters and list elements. Standard library checks follow import aliases and changes to collections. Explicit types constrain methods, functions, generic records, iterators and option or result payloads. Named fields, shorthand, `..base` updates and enum payloads use the declared types, including across local modules.
- Destructured bindings keep their types through `let`, conditional bindings, matches, callbacks and loops. The compiler checks comprehension results and follows keys and values through maps and their views, including when a generic call supplies the collection. Range endpoints must agree. The checker also follows [iterator callbacks](docs/api/iter.md), text, Unicode and byte views through module aliases.
- The compiler and editor check `break` values against the enclosing loop and `?` against the nearest [try block](docs/language.md#handle-failure-in-a-block), function or callback. The error type must agree even when a generic call changes the successful value.

#### Standard library

- [Lazy iterators](docs/api/iter.md) work in `for` loops and comprehensions. Map, filter, batch and combine streams, save a tail for later or stop early on an infinite source. The 31 new calls work natively, in embedded modules and in compiled WebAssembly.
- [Graphs](docs/api/graph.md) support ordered traversal, reusable shortest paths, dependency ordering and weak and strong components. [Stacks and ordered multimaps](docs/api/collections.md) preserve earlier versions and repeated values. These APIs are written in RustV and work natively, in embedded modules and in compiled WebAssembly.
- [Vectors and matrices](docs/api/matrix.md) support compensated dot products, matrix arithmetic, linear solves, reusable LU factors, inverses and least-squares fits. All 28 calls are implemented in RustV and available in native, embedded and compiled WebAssembly programs.
- [Sample statistics](docs/api/stats.md#choose-a-typical-value) add weighted and trimmed means, quantiles, histograms, ranks, correlations, trend lines and smoothing. Native and compiled WebAssembly programs share the RustV implementation.
- [Unicode text](docs/api/unicode.md) supports canonical and compatibility normalization, grapheme indexing and edits, word and sentence boundaries, and display-column formatting. Use the same calls in native and compiled WebAssembly programs.
- [Typed JSON and streaming](docs/api/json.md) report nested error paths and RustV types. Decode selected fields, update values by JSON Pointer, read JSON Lines or feed a stream of UTF-8 chunks. These calls work natively and in compiled WebAssembly.
- [CSV records](docs/api/csv.md#decode-named-columns) use `csv struct` to match columns by name or position. Read optional fields, write a header even for an empty typed list and locate bad values by record and column. In-memory conversion works in compiled WebAssembly too. Native streams can read and write typed records one at a time.
- [File operations](docs/api/fs.md#own-a-temporary-directory) support owned temporary directories, staged directory publication, byte-limited file and tree copies, and transactional UTF-8 edits. A failed callback leaves the previous content in place. Concurrent edits through `fs.update_text` in the same process detect conflicts.
- [HTTP clients](docs/api/http.md#reuse-a-client) reuse connections and support typed JSON, form and binary requests. Inspect headers, stream a response with a byte limit or close it early. Each request shares one deadline across the queue, headers and body.
- [Task groups](docs/api/task.md#finish-or-cancel-a-group) support cancellation, gathering and cleanup on failure. Submit read-only closures and run [bounded parallel maps](docs/api/task.md#bound-parallel-work) in input order. Use [child tokens and timeouts](docs/api/task.md#stop-a-branch-of-work) or [cancellable retries](docs/api/task.md#retry-temporary-failures) with a delay cap.
- [Parameterized tests and generated inputs](docs/api/test.md#check-rows-of-data) support named cases, seeded trials and automatic reduction of failing inputs. The failure record preserves the original input and the seed for replay.

#### Projects and tools

- [`rustv lint` and `rustv fix`](docs/toolchain.md#inspect-and-fix-code) find unused code and suspicious control flow. Preview automatic edits or require a clean check in CI. RustV verifies proposed changes together before applying them.
- [Line coverage](docs/toolchain.md#measure-line-coverage) in `rustv test` reports missed RustV lines per file. Use `--filter` to measure selected tests, `--lcov FILE` to save a report and `--min-coverage PERCENT` to enforce a minimum.
- [`rustv bench`](docs/toolchain.md#compare-benchmarks) measures median times over multiple samples. Save named reports, list previous measurements and check per-case changes against a regression limit.
- [`rustv doc`](docs/toolchain.md#generate-a-project-api-reference) generates a searchable, self-contained HTML reference or JSON from checked project signatures and comments. Use `--private` for module helpers and `--check` to detect a stale file.
- [Editor completions](docs/toolchain.md#editor-support) suggest unused named arguments, methods, record fields and enum variants. The language server includes 2,044 call signatures and 671 record fields across the standard library, Lantern and SDK. It can suggest these without an installed manual. Choose a standard call to add its missing import. Go to Definition and Find References follow nested fields and record labels.
- [Search and rename symbols](docs/toolchain.md#editor-support) across project files, tests and unsaved edits in the language server and RustV Language Tools 0.5.0. Rename checks the proposed sources together and follows trait implementations and named arguments.
- [`emit-sync --inline`](docs/embedded.md#existing-rust-or-webassembly-application) emits RustV functions directly into a Rust module you name. It works with source maps.
- [API example checks](docs/README.md#maintain-the-guides) can type-check the current Markdown and attached files before a site build. Pass `--from-source --check` to `tests/docs_api.py` and set `--jobs` to limit parallel compilers.
- [Source compatibility checks](docs/toolchain.md#check-source-compatibility) replay a previous release's RustV files across all three compiler stages. Include `--lint` to compare diagnostics.

### Changed

- The compiler shares one token list while reading declarations and expressions. It checks delimiters in place, indexes inferred expressions by token position and reuses field names when checking reads and assignments. Operator chains reuse precedence checks, recurse only for tighter operators and share the same grouping information between type checking and code generation.
- SDK verification checks offline upgrades from 0.0.4, Windows ZIP permissions and matching outputs for native and compiled WebAssembly programs. Apple Silicon development checks can also run on macOS 26.
- [Incremental builds](docs/toolchain.md#reuse-work-between-edits) accept `rustv build --incremental-dir DIR`. Multi-file projects keep module names stable through source-list edits. Portable SDKs can now reuse backend objects across staged links, including programs built together.
- Portable SDK and Lantern component archives use stronger compression, sorted entries and fixed timestamps. Packaging the same files again with the same tools produces the same checksum.
- Optimized SDK applications built with `rustv build -O` omit debug sections while retaining function symbols. Windows MSVC builds use a content-based linker timestamp in this mode.
- Simple byte, list, map and set lookups read local values and fields directly. A simple comparison such as `names[i] == key` can also borrow the element. If the index or the other operand can modify the list, the comparison keeps the original snapshot. `text_append` reads literals and values from a different binding without copying the suffix. `text_join` borrows simple lists, separators and small groups of literal or local strings. The compiler also avoids cloning known scalar locals and boxing calls to small functions without nested calls.
- [Frontend benchmarks](docs/toolchain.md#compile-speed) can compare the current stages with a previous compiler using the same input files.
- RustV now indexes declaration headers before reading function bodies. The compiler runs its twelve RustV components synchronously, avoiding task allocation in the frontend. The bootstrap report compares each component and the combined output across all three stages. SDK builders discover the same sources automatically.

### Fixed

- An HTTP stream releases its request slot on the final chunk of a known-length body. A client with one slot can make the next request without an extra read.
- Missing imports in type paths now point to the module name in annotations, signatures and explicit type arguments. All compiler stages suggest standard imports and nearby aliases.
- In mixed Cargo projects, type errors in ordinary RustV modules no longer hide errors in native siblings. Short diagnostics point to both original files.
- Translation benchmarks wait directly for compiler exit. Short runs on Unix no longer include up to 50 milliseconds of polling delay.
- Windows updates initialize PowerShell's own module path. The installer verifies SDK downloads with SHA-256 even when `Get-FileHash` is unavailable.
- `rustv --modules` lists `iter` after `io` so tools can continue to rely on alphabetical output.
- Passing a named callback with accidental parentheses reports how to pass it by name. A call that returns a function can still supply a callback, including through a module alias or an indexed collection.
- A compiler source edit made during an active build now triggers a rebuild on the next `make`. A failed bootstrap stage keeps the previous complete file.
- A submitted task can use a captured comparator, sequence callback or retry operation. Cancelling a retry preserves changes already made to local variables.
- Cancelling a function now cancels unfinished `spawn` children, including during the implicit join. An ordinary early return still waits for them.
- A stored function can call its own enclosing function or method, including through a function reference. Closures after an early-return `if` and different closures returned along separate paths keep the declared function type.
- Embedded RustV modules now let user declarations take precedence over value helpers, matching native programs.
- A local binding can share a name with a declared function used as a callback, including after record destructuring. Use parentheses to select the stored local function explicitly.
- The manual links generic calls such as `json.decode_at::<int>(doc, key)` to their API entries, including calls with nested type arguments.
- A tuple or grouped expression can follow a standalone `if`, `match` or `loop` again. This keeps list comprehensions such as `collections.changes` working with first-class functions.

## [0.0.4](https://github.com/ktheindifferent/RustV/releases/tag/v0.0.4) — 2026-12-14

### Added

#### Language and type checking

- Return several typed values with [tuples](docs/language.md#tuples). Read and update fields by position, unpack nested patterns in bindings, loops and matches, and use tuples as ordered keys or typed JSON arrays. The language server follows names introduced by destructuring.
- Give a type a reusable name with [`type` and `pub type`](docs/language.md#type-aliases). Generic aliases support forward references and local modules. Editor suggestions follow aliases through record and tuple fields.
- Choose [type arguments at a call](docs/language.md#explicit-type-arguments), including `json.decode::<Config>(raw)` and `none::<int>()`. Use `_` to infer individual slots. Signature help skips commas inside a type list.
- Infer [parts of a local type](docs/language.md#partial-type-inference) with `_` in annotations, collection constructors, callback results and nested call arguments. RustV now parses generic parameter lists and explicit call arguments in its own compiler sources. Deeply nested types report a source error.
- [Name arguments](docs/language.md#named-arguments) at calls to RustV functions. Pass labels in any order after positional values, with signature help, navigation to parameters and diagnostics for duplicate or missing arguments.
- Destructure tuples and records in [inline callbacks](docs/language.md#inline-callbacks) such as `seq.map(pairs, |(name, count)| count)`. Use `as` to retain the whole value. Editor navigation and field suggestions follow the parameter bindings.
- Build [maps and sets](docs/language.md#map-and-set-literals) with `map[key => value]`, `set[item]`, spreads and comprehensions. Add types directly to list, set and map literals. Signature help accounts for nested type arguments, and playground field suggestions follow collection elements.
- Use [`loop` expressions](docs/language.md#loop-expressions) to produce values with `break value;`. A loop can return a tuple, propagate an error with `?` or supply the last value of a function.
- [Keep failures local](docs/language.md#handle-failure-in-a-block) with `try option` and `try result` blocks. A failed `?` ends the block and preserves the original error.
- Use [ordinary quoted strings inside interpolated fields](docs/language.md#put-values-into-text), including `f"{text_join(names, ", ")}"`, nested formatting and named arguments. The earlier escaped quotes still work.
- [Read a typed pattern](docs/language.md#read-a-level-with-a-typed-pattern), try alternatives in `if let`, `while let` and `let … else`, and share record loaders with the `json` generic bound. Compiler errors and editor suggestions identify the bound.
- Catch misspelled types and incorrect type argument counts in [compiler diagnostics](docs/language.md#read-a-compiler-error), including unused code. `rustv check` and editor diagnostics can show several locations together. Apply unambiguous name fixes in the editor or playground.

#### Standard library

- Combine lists with [`seq.zip` and `seq.zip_exact`](docs/api/seq.md#tuple-operations), split pairs with `seq.unzip` and retain positions with `seq.enumerate`. Convert [ordered maps to pairs and back](docs/api/collections.md#ordered-map-entries) with a choice of replacing or rejecting duplicate keys.
- [Update, transform and merge maps](docs/api/collections.md#transform-map-values), group keys by value and compare snapshots with `collections.changes`. Fallible callbacks stop at the first error in key order.
- Combine [options](docs/api/option.md#pairs-and-lists) and [results](docs/api/result.md#pairs-and-lists) with `zip` and `collect`. Split optional pairs with `option.unzip`, combine successes with `result.zip_with` and keep all errors with `result.partition`.
- Load typed records and collections with [json.decode and json.from_value](docs/api/json.md#decode-a-known-shape) in the playground and compiled web programs. Keep 64-bit IDs, ordered maps, sets, nested records and missing optional fields when sharing data with desktop programs. Compressed file snapshots still need the full native SDK.
- Distinguish NaN from either infinity with [`math.is_nan` and `math.is_infinite`](docs/api/math.md#classify-floating-point-values) and their `f64` variants. The Rust importer translates the matching methods. Generated embedded helpers avoid self-comparisons that trigger Clippy.
- Use [bounded deques](docs/api/collections.md#keep-a-short-history), [stable partitions, reverse search and uneven zips](docs/api/seq.md#split-a-team-and-pair-the-players) to keep move histories and build teams. [Wrap dialogue, remove indentation and stream nonblank lines](docs/api/text.md#lay-out-a-dialogue-box) in native and browser programs.
- [Send and receive complete TCP messages](docs/api/net.md#exchange-complete-messages) or request an exact byte count. A timed-out read leaves partial data available to the next reader. [Limit queue sends and cancellation waits](docs/api/task.md#limit-a-wait) with timeouts.
- Read a [bounded UTF-8 file](docs/api/fs.md#load-a-small-utf-8-file) with `fs.read_text_bounded`.
- [Upgrade a versioned save](docs/api/storage.md#upgrade-a-save) with `storage.load_versioned` and `storage.save_versioned`. A damaged slot or newer version stops an older game from overwriting progress.

#### Projects, SDK and browser tools

- [Export a console program](docs/cli.md#export-a-console-program) as a standalone HTML file from the playground or `rustv web --console --playground`. With the compiled web target, use `rustv web --console` for HTML or a raw WebAssembly module. The console supports arguments, line input, separate output streams and exit codes.
- [Lock local dependencies](docs/toolchain.md#lock-local-dependencies) with `rustv lock`. A `--locked` build checks nested libraries and embedded assets while leaving your application's own code free to change.
- [Trace a later loop iteration](docs/playground.md#trace-a-program) by choosing a source line and visit number. Step out of a call to inspect the next recorded step in its caller.
- Portable release builds include [precompiled data libraries](docs/portable-sdk.md#precompile-data-libraries) for Rust hosts. Use `--sdk-crate` to select timestamp and identifier serialization, time zones, SQLite, Tokio or tracing without rebuilding dependencies. The installed SDK check now runs a typed SQLite round trip.
- A [matching Lantern component](docs/portable-sdk.md#add-lantern-to-a-release-kit) adds native windows, sound, preview rendering and compiled WebAssembly exports to a portable release kit. Use `rustv sdk list` to check availability, `rustv sdk add lantern` to install it and `rustv sdk verify lantern` to check the files offline. The installers and `rustv update` can include the engine in one step. macOS exports locate the bundled LLVM library even when launched outside a Rust shell.
- [RustV Language Tools 0.4.0](.vscode/extensions/rustv) supports the new syntax, completion and navigation through tuple patterns and aliases, and signature help for generic and named calls.

#### Lantern

- Drive [named animation clips](docs/api/lantern.md#queue-a-landing-animation), [pause a slide](docs/api/lantern.md#pause-a-sliding-scene) and [jump from ledges](docs/api/lantern.md#jump-from-a-ledge) in Lantern. The controllers also work in tests without a window.
- Add a [keyboard, gamepad and touch menu](docs/api/lantern.md#choose-from-a-menu), draw progress meters, [turn solid tiles into platforms](docs/api/lantern.md#turn-tiles-into-platforms) and [select a sprite by animation frame](docs/api/lantern.md#draw-the-current-pose).
- [Paint embedded JSON levels](docs/playground.md#edit-an-embedded-level) directly in **Tiles**. Apply several maps together, undo in one step and download the edited files with the game.

### Changed

- [Watch project edits](docs/toolchain.md#watch-for-changes) with `--locked`, test name filters and an optional `--incremental-dir` cache. Use `rustv check --incremental-dir DIR` for a single cached check. Plain checks ignore the build cache setting. The watcher skips timestamp-only saves and detects changes to large RustV sources even when the size and timestamp stay the same.
- Compare plain bindings and fields without cloning their values. Computed operands keep snapshot semantics. The compiler reuses type imports within each file and skips unnecessary callback scans. Run `make bench-frontend` to compare translation across all three stages.
- RustV now parses pattern heads, variant paths and field selectors in [a sixth self-hosted compiler component](compiler/patterns.rv).
- Native calls to collection operations and callback-free sequence, grid, music, history, option and result helpers avoid boxing a future per call.

### Fixed

- Portable release packaging rejects a mismatched offline manual before it can ship with the compiler and break HTML exports.

## [0.0.3](https://github.com/ktheindifferent/RustV/releases/tag/v0.0.3) — 2026-12-14

### Added

#### RustV projects, language and editor

- Create an application with `rustv new`, a library with `rustv new --lib` or a visual project with `rustv new --lantern`. [RustV.toml](docs/toolchain.md#rustv-projects) selects an entry, source files and local dependencies. Use `rustv sources` to inspect the result.
- Split a project into [local modules](docs/language.md#local-modules) with private helpers, `pub` declarations and per-file aliases. Native and browser programs resolve the same names. Existing files without a module keep the shared namespace.
- [Combine generic bounds](docs/language.md#combine-bounds) on functions, records and enums. Use `add` for addition, `number` for arithmetic, `show` for interpolation and `send` for native task values. Compiler errors suggest missing bounds.
- [Keep the whole matched value](docs/language.md#keep-a-matched-value) with `pattern as name` while unpacking lists, records and variants. Use captured values in guards and filtered loops. Editor completions now suggest unused generic bounds.
- [Read binary records in synchronous modules](docs/embedded.md#read-binary-records-from-a-host). `emit-sync` and `--rust-host` accept `use std bytes;` for buffer operations and lazy line iteration without extra host dependencies.
- Format sources and tests with `rustv fmt`. Use `--stdout` for a single-file preview or `--check` in CI. Formatting leaves local dependencies untouched.
- [Run tests](docs/toolchain.md#run-tests-and-benchmarks) with `rustv test`, select cases with `--filter` and time benchmarks with `--bench`. Failed assertions point to the RustV file, line and column, including inside helpers. New library projects include a test. [std test](docs/api/test.md) provides assertions and fixture readers for native and browser programs.
- Repeat checks, builds, tests or runs after project edits with `rustv watch`. The watcher follows manifests, local dependencies and fixture changes.
- [Manage the local SDK](docs/portable-sdk.md#manage-the-sdk) with `rustv doctor`, `rustv docs` and `rustv update`. Check for a newer stable release, install a selected version or verify an offline archive before switching kits.
- Use [`rustv lsp --stdio`](docs/toolchain.md#editor-support) or the [VS Code extension](.vscode/extensions/rustv) for completions, hover, signature help, navigation, references, an outline, diagnostics, quick fixes and formatting. Unsaved project files are checked together. Run project tests or launch a live Lantern preview from the editor toolbar. Build the extension with `make vsix`.
- [Create a Lantern game from VS Code](docs/toolchain.md#editor-support) in a trusted folder. Search the installed compiler's starters, open the new project with sample tests and try **Play with Tests**. Other editors can read the same list with `rustv new --lantern --list --json`.

#### Offline playground and lessons

- Edit multiple RustV files in the [offline playground](docs/playground.md), jump to errors across tabs and download a project that runs with the CLI. Export whole Lantern projects with `rustv web --playground`, including assets relative to each file.
- [See where a project can run](docs/playground.md#run-a-downloaded-project). The playground checks every source tab for native imports and calls, links to their first use and offers terminal commands for your project.
- [Practice with function checks](docs/playground.md#practice-with-function-checks) in six new lessons. Trace a missed case, save your progress in the browser and download the same 38 examples as `rustv test` projects. Use [`rustv new --exercise --list`](docs/toolchain.md#start-a-practice-project) to start from the terminal with the offline manual.
- [Run project tests](docs/playground.md#run-project-tests) in the playground. Follow a failed assertion to its source or trace a single test. Try the station sign lesson with text and binary fixtures. Reopened exercise ZIPs keep your test edits.
- [Trace a program](docs/playground.md#trace-a-program) in the playground. Step through statements, inspect locals and return values, jump between files and see which lines ran most often. Pause a Lantern game and trace one frame at a time.
- [Paint a Lantern tile map](docs/lantern-sketch.md#hide-treasure-on-a-map) in the playground. Draw with sprites, fill regions, undo a brush stroke and save a transparent PNG. Edits update the selected source file and travel with project downloads. Undo also restores the active file and selection after opening a different project.

#### Lantern games

- Run `rustv test` and `rustv watch test` on Lantern games with a core SDK. [Test movement and scoring](docs/lantern-web.md#check-the-harvest-in-pearlight) without a display. A case that needs the native engine identifies the call and fails without interrupting other cases.
- [Play and inspect a Lantern game](docs/lantern-web.md#preview-a-game-while-you-edit) with `rustv play`. Sample colors, inspect frame timing and reload game assets on save. With [`--tests`](docs/lantern-web.md#test-movement-while-the-game-runs), download a movement test and [check Pearlight's harvest](docs/lantern-web.md#check-the-harvest-in-pearlight) without restarting the game. Run `rustv package` to share one offline HTML file.
- Add `--with-tests` to `rustv new --lantern` or choose [Add sample tests](docs/playground.md#run-project-tests) in the offline playground. All 25 starters include RustV tests. Try a wing sheet, a bell octave, a postcard round trip or the growth rules in Tiny Terrarium.
- [Play Pearlight](docs/lantern-sketch.md#bring-the-harvest-home), a three-grove Lantern game with keyboard, touch and controller input. Create a local copy with tests and a perfect run using `rustv new --lantern --template pearlight --with-demo --with-tests orchard`.
- [Dig for treasure in Pocket Cove](docs/api/lantern.md#paint-a-tile-map). Turn rows of sprite IDs into a Lantern map with `tile_map`. Use the same map for drawing, pointer input and paths across the board.
- [Switch scenes during a fade](docs/api/lantern.md#switch-scenes-during-a-fade) and [slide or bounce through a frame](docs/api/lantern.md#slide-or-bounce-through-a-frame) with Lantern. Movement reports floor support, contact normals and unused time after eight impacts.
- [Customize movement and gamepad triggers](docs/api/lantern.md#adapt-movement-to-a-player) in Lantern. Sunskip keeps touch and controller buttons when you change the jump key and adjusts the prompt to fit longer names.
- [Add a continuous stream of particles](docs/api/lantern.md#float-embers-over-a-campfire) with Lantern emitters. Change the wind, spawn area and colors, or sample any time again to draw your own trails in a replay.
- [Light a scene](docs/api/lantern.md#light-a-night-garden) with up to 64 colored point lights per pass. Lantern supports ambient lighting, additive glow, saturation, vignettes and scanlines in native games and both browser players.
- [Recolor a sprite](docs/api/lantern.md#recolor-a-sprite-with-a-fragment-shader) with `lantern.shade`. A RustV fragment callback receives the coordinates and original RGBA value of each pixel and returns a new color.

#### Standard library

- [Send typed messages](docs/api/task.md#listen-to-several-queues), wait on several queues, close and drain a channel or cancel a group of waits with `std task`. Existing text channels keep their original spelling.
- [Draw from either end of a deque or schedule work by priority](docs/api/collections.md) with `std collections`. Jobs of equal priority keep their arrival order. Use `map_first_key` and `map_last_key` to read the ends of an ordered map.
- [Read a file in the background](docs/api/fs.md#stream-a-file-in-the-background) with bounded `fs.lines` and `fs.chunks` queues. `fs.watch_next` reports individual edits, affected paths and when to rescan.
- [Connect with `std net`](docs/api/net.md) for name resolution, TCP, UDP and WebSocket clients and servers. The native examples run on loopback and pick their own ports.
- [Authenticate data with `std crypto`](docs/api/crypto.md) using random bytes, HMAC-SHA256, HKDF-SHA256, AES-256-GCM and Ed25519. Portable builds can now read existing `encoding.open_aes256_gcm` messages.
- Generate tones and [measure audio frequencies](docs/api/pcm.md#find-a-note) with RustV FFTs, inverse transforms, spectra, Hann windows and spectrograms. The same source runs in the playground and synchronous callbacks.
- [Color and layer images](docs/api/raster.md#make-a-two-color-sprite) with grayscale, threshold, tint, blur, pixelation and clipped overlays. Averaging a region ignores colors from fully transparent pixels.
- [Save settings and high scores](docs/api/storage.md) with `std storage` on desktop and in standalone Lantern games. Editing, recording and replaying a game use temporary saves. A web player warns if an existing save is unreadable or another window changed it.
- [Copy and paste text or request desktop notifications](docs/api/system.md) with `std system` on Linux, macOS and Windows. Native applications can handle missing helpers and unavailable desktop sessions as ordinary errors.

#### Portable SDK and packages

- For repeated edits, use [`--cache-dir DIR --incremental`](docs/portable-sdk.md#reuse-unchanged-target-links) with the portable compiler. It restores unchanged executables and keeps per-target compiler work for changed RustV programs. The first build uses extra disk space.
- [Build several programs](docs/portable-sdk.md#build-several-programs) with one portable compiler invocation. A TOML manifest can mix RustV applications and Rust hosts, share sources and name precompiled libraries. Repeat `--program NAME` to build a subset without requiring other programs' SDK packages. A failed build preserves the previous set of executables.
- Link a Rust crate root and synchronous RustV modules with [`build --rust-host`](docs/portable-sdk.md#compile-a-rust-host). Use `sdk-crates` to inspect the portable kit and repeat `--sdk-crate NAME` to select its installed libraries. The listing supports consumers that close their pipe early. Set `RUSTV_INCREMENTAL_DIR` to reuse intermediate compiler work across edits, separated by target, host source and test mode.
- [Share a Rust ordered map with a synchronous module](docs/embedded.md#share-an-ordered-map-with-rust). Use `RvMap::as_map` to borrow the index and `into_map` to recover a uniquely owned tree without copying its entries.
- Prepare [headless portable SDKs](docs/portable-sdk.md#skip-graphics-for-command-line-programs) for command-line applications. `--headless` skips QR, raster, SDL and Lantern dependencies for every selected target.
- Prepare [native linker inputs](docs/portable-sdk.md#prepare-native-linker-inputs-once) with `--prebuilt-runtime` for Linux GNU and macOS on x86-64 and ARM64 and Windows GNU on x86-64. A relocated kit can link applications with its own Rust backend and LLD. The host still supplies a macOS SDK for Apple targets.
- [Export prebuilt targets](docs/portable-sdk.md#export-prebuilt-targets) with `rustv targets --export DIR`. Repeat `--target` to select just the packs you need. A matching native kit can use them with `--sdk-root` even when the local compiler lacks those targets' Rust standard libraries.
- Prepare [precompiled data libraries](docs/portable-sdk.md#precompile-data-libraries) with `--data-libs` for Serde timestamps, time zones, UUIDs and IP networks, SQLite statement caching and backup, async file access and tracing.
- Compress bytes and expand gzip members within an output limit with [the gzip SDK package](docs/api/gzip.md). [Extend an installed SDK](docs/portable-sdk.md#extend-an-installed-sdk-offline) offline using its precompiled dependencies.
- Create [ZIP files](docs/api/zip_writer.md) from named byte buffers with `zip_writer`. The writer uses consistent timestamps and file modes across platforms. Portable kits can precompile this package and the Rust `zip` crate for every selected target.
- Create SQLite files and commit checked batches through [`sqlite_store`](docs/api/sqlite_store.md). This SDK package reuses the bundled engine. The existing `sqlite` reader stays read-only.
- [Read processor details](docs/api/host_metrics.md#describe-the-processor) with `host_metrics.topology()`. Display the model, physical cores and online logical processors independently of the worker count available to a program.
- [Find local volume roots](docs/api/volume_metrics.md) on Linux, macOS and Windows with `volume_metrics.local()`. Use the precompiled SDK package to see which roots to check, then request capacity with a timeout for each path.
- [Read Linux pressure and group limits](docs/api/pressure_metrics.md) using the precompiled `pressure_metrics` package. Choose the current process's cgroup v2 or request individual system pressure files. Other platforms return absent readings.
- [Read Windows performance counters](docs/api/windows_metrics.md) with the precompiled `windows_metrics` package. Sample local CPU, memory and disk counters together and keep partial readings when an individual counter is unavailable.
- [Visit a directory in batches](docs/api/directory_reader.md) with `directory_reader`. Use `next_paths` to filter by name before requesting metadata, or `open_if_present` to distinguish a missing directory from an open error. Read a regular file up to a byte limit and get its age from the same open handle. The package installs offline on compatible 0.0.2 kits.
- [Inspect one local file entry](docs/api/file_metadata.md) on a worker, including a final symlink. The `inspect.rv` example reports a missing path separately from an I/O error and prints size, type, modification time and age when available. The portable `file_metadata` package also installs offline into compatible 0.0.2 kits.
- [Read Linux clock synchronization](docs/api/clock_metrics.md) with the precompiled `clock_metrics` package. Keep reported clock faults separate from unavailable observations.
- [Add Linux pressure and clock readings offline](docs/portable-sdk.md#extend-an-installed-sdk-offline) to a compatible portable kit, including 0.0.2. The extension builds just the selected bindings with the kit's existing libraries.

#### Contributing

- Added a shared [project context index](PROJECT-CONTEXT/README.md) and [contributor instructions](AGENTS.md) for development decisions and verification.

### Changed

- The [Linux x86-64 Lantern SDK](docs/lantern.md#use-the-linux-lantern-sdk) now includes the offline playground alongside native windows and compiled WebAssembly games. The default LanternEngine revision is GPL-3.0-only. The SDK includes the adapted engine sources, license and checksums for each target.
- With [portable incremental builds](docs/portable-sdk.md#reuse-unchanged-target-links), ordinary RustV applications can reuse the executable on each target after comment or spacing edits and reordered imports. The compiler translates the files first and checks the generated code, imports, assets and link inputs. Lantern builds still track the full source.
- [Extend exported target packs](docs/portable-sdk.md#extend-exported-packs) with `tools/extend_portable_sdk.py --sdk-root DIR`. The tool uses each pack’s Rust standard library and writes the extended packs to a new directory. The receiving SDK only needs its native target.
- Adding, moving or removing files in a [portable program](docs/portable-sdk.md#reuse-unchanged-target-links) replaces the previous cached executable for that manifest, program and target. Reordering the list can reuse the existing build. With `--incremental`, unchanged files keep their generated module names across source list edits.
- Native programs construct positional records directly in field order, removing a suspension point per value. When a field has the wrong type, the compiler now points to the argument, even in a nested constructor. Common in-memory text, math, JSON and collection operations use direct awaits. Constructors used as callbacks or spawned tasks retain their asynchronous interfaces. Recursive functions keep their existing indirection.
- [JSON field and pointer reads](docs/api/json.md) on native targets copy only the selected value when the input is a variable or record field and the key is a literal, variable or field. Scalar conversions and type checks can also skip copying the tree. Computed arguments still run in source order.
- [Separate test files](docs/playground.md#run-project-tests) stay in downloaded projects. Regular playground runs and HTML exports skip `tests/*.rv` and top-level `*_test.rv` or `*.test.rv`, matching the CLI. Move any application helpers with these names to regular source files. Earlier playground ZIPs still open.
- The playground's sprite editor recognizes shared RGB constants in the active source file. Recolor a single swatch in [Sprites](docs/lantern-sketch.md#paint-the-kitten) or edit the shared value in Tune. Both dialogs show the active file name.
- Web export tests now check that `rustv web` leaves both `main.rv` and `RustV.toml` unchanged. Replay tests compare the active frame numbers and the final exit status on both browser players.
- Portable builds with [`--cache-dir`](docs/portable-sdk.md) now calculate the SHA-256 digest while copying the executable on both saves and restores. The file format is unchanged. The usual compiler change still invalidates old links.
- `rustv doctor` checks installed target packs and prebuilt runtime digests. Its full check links all selected platforms and runs a test program only when a host target is present. Portable SDK preparation uses the correct target linker for Rust dependencies that produce shared libraries.
- The [one-command installers](README.md#install-rustv-with-one-command) and [offline instructions](README.md#install-rustv-offline) use the same 0.0.3 portable SDKs on Linux, macOS and Windows, including ARM64.
- The SDK exposes `rustv` alongside `rustv1`. The checkout's `./rustv` runs the native compiler after `make compiler`. Use `./rustv-prototype` for the historical Python subset.
- Build a portable kit with the release selection using `--release-packages`. The SDK builder, archive checks and API guides read package metadata from the workspace manifests.
- Check, run and build commands accept the current project. Directory inputs discover sibling sources. [`rustv build --sdk-only`](docs/toolchain.md#requiring-precompiled-dependencies) checks all selected sources for Cargo imports and skips separate tests. Use an explicit file list or set `package.sources` for a smaller selection.
- The compiler now parses statement forms and primary expressions in RustV. [`make bootstrap-report`](docs/toolchain.md#bootstrap) measures the RustV components and checks that three compiler stages generate identical code.

### Fixed

- The portable SDK tests now check [link cache reuse](docs/portable-sdk.md#reuse-unchanged-target-links) even when the CI runner sets a library search path. Builds with a library override still relink.
- Type errors in borrowed JSON reads, list lengths and option or result checks now point to the offending argument, including repeated uses of the same field.
- After `make docs`, the local Lantern SDK finds the manual for `rustv docs`, `rustv play` and `rustv web --playground`. You can build the manual and engine in either order.
- Linux SDK archives now include the nested unit tests that accompany the pressure and Windows metrics source files.
- The playground [sprite editor](docs/lantern-sketch.md#animate-a-pair-of-claws) recognizes sheets such as Butterfly when a separate function returns the artwork. You can edit one pose without changing the others.
- The offline manual workflow now builds the project manifest reader before checking every Lantern starter on a clean runner.
- [`rustv doctor`](docs/portable-sdk.md) and its quick check now name missing Lantern core files needed by `rustv check` and `rustv test`. Headless SDKs still omit Lantern.
- Records named `list_len`, `is_some`, `is_none`, `is_ok` or `is_err` now accept variables and fields in constructor calls, just like literals.
- Commands run inside a project now recognize `src/lib.rv` and keep the package's tests, fixtures and dependencies when started from `src/` or `tests/`. Editor discovery stops at nested Git repositories.
- Compiled web games accept a controller tap without a list of buttons still held, matching the playground.
- Pearlight starts on the first tap or key press after you use the preview tools. Switching away during a round still pauses the game.
- Portable Windows SDK builds no longer warn about the unused vault helper or the Unix directory sync import.
- Windows creates save files and locks with the current user as owner, including when running as an administrator. The installed SDK test checks ownership and permissions after concurrent saves without loading a PowerShell module.
- Fixed the Windows compiler build after the link cache change. Its cache entries keep the four-byte zero permissions field on both x86-64 and ARM64.
- ARM64 Linux GNU kits prepared with `--zig` or `--prebuilt-runtime` keep the Cortex-A53 linker workaround when linking shared dependencies and applications.
- Options can be compared with `none()` for any payload, including records and generic values without an equality bound. Direct checks of variables and fields borrow the option. Two literal `none()` values compare equal. Try [checking for an empty seat](docs/language.md#check-for-an-empty-seat) in the playground. Comparing record and enum values still requires `eq` or `copy`. The playground now enforces this for empty options, results and collections with known types, including values returned by functions.
- The playground resolves nested generic field types in the module where the record was declared. An application can use a record with the same name as a library type.
- Portable SDK preparation can generate Lantern check metadata on stable Rust 1.94.
- The offline source mirror check now accepts a temporary directory reached through a symbolic link, including the default macOS temporary directory.
- The API example checker now selects the Lantern SDK when a program draws a frame, even if the call it teaches works in the core SDK.
- The interactive and printable manuals label [Rust hosts and RustV modules](docs/embedded.md#share-an-ordered-map-with-rust) separately. Only RustV snippets link to RustV calls and playground lessons.

## [0.0.2](https://github.com/ktheindifferent/RustV/releases/tag/v0.0.2) — 2026-12-13

- Shipped portable SDKs for x86-64 and ARM64 Linux, macOS and Windows, with matching Rust and Cargo tools and one-command installers.
- Added the offline manual, interactive playground, 24 Lantern starters and standalone HTML export.
- Extended language and library support with named constants, string interpolation, ordered sets, record updates, nested patterns, SQLite snapshots, loopback HTTP and host metrics.

## [0.0.1](https://github.com/ktheindifferent/RustV/releases/tag/v0.0.1)

- Initial x86-64 GNU/Linux release.
