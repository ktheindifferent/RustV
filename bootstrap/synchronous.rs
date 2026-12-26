// SPDX-License-Identifier: GPL-3.0-only
//! Synchronous modules for fixed-step engines and other callback hosts. The
//! generated module needs only Rust's standard library on its target.
use super::{compile_sources, Libraries, Result};
use std::collections::{HashMap, HashSet};
use std::{fs, path::Path, process::Command};

#[cfg(not(target_arch = "wasm32"))]
pub(super) const USAGE: &str = "rustv1 emit-sync [--source-map] [--inline|--slices|--export-runtime|--use-root-runtime|--use-runtime PATH] SOURCE... -o MODULE.rs";

#[derive(Default, PartialEq)]
pub(super) enum Runtime {
    #[default]
    Local,
    Export,
    Import(String),
}

// This path is inserted into two Rust use statements. Accept only
// crate-relative identifiers. The host compiler resolves the modules.
pub(super) fn runtime_path(path: &str) -> Result<String> {
    #[cfg(rv_scanner)]
    fn identifier(part: &str) -> bool {
        super::scanner::rv_runtime_component(part.to_owned())
    }
    #[cfg(not(rv_scanner))]
    fn identifier(part: &str) -> bool {
        !matches!(part,
            "_" | "as" | "break" | "const" | "continue" | "crate" | "else" |
            "enum" | "extern" | "false" | "fn" | "for" | "if" | "impl" |
            "in" | "let" | "loop" | "match" | "mod" | "move" | "mut" |
            "pub" | "ref" | "return" | "self" | "Self" | "static" | "struct" |
            "super" | "trait" | "true" | "type" | "unsafe" | "use" | "where" |
            "while" | "async" | "await" | "dyn" | "abstract" | "become" | "box" |
            "do" | "final" | "macro" | "override" | "priv" | "typeof" | "unsized" |
            "virtual" | "yield" | "try" | "gen")
            && part.starts_with(|c: char| c == '_' || c.is_ascii_alphabetic())
            && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    }
    if path.strip_prefix("crate::").is_some_and(|rest| rest.split("::").all(identifier)) {
        return Ok(path.to_owned());
    }
    Err("--use-runtime requires a crate path such as crate::model::rustv".into())
}

// Specialize only the compiler's own value helpers. Application expressions
// and calls use the normal parser, which emits direct calls in this mode.
fn support(export: bool) -> String {
    let sort = include_str!("sorting.rs")
        .replace("impl AsyncFn(", "impl Fn(")
        .replace(".await", "");
    [
        "use std::sync::Arc;\n",
        // The host may use Rust 2018, where checked conversions are not
        // part of the prelude. Import traits without binding their names.
        "use std::convert::{TryFrom as _, TryInto as _};\n",
        include_str!("value_types.rs"),
        // Match the native prelude. Import helpers by glob so a user
        // function or record can take precedence in the enclosing module.
        if export {
            "#[doc(hidden)]\npub(crate) mod __rustv_prelude {\nuse super::Arc;\n"
        } else {
            "mod __rustv_prelude {\nuse super::Arc;\n"
        },
        "pub use super::{RvBox, RvList, RvMap, RvSet};\n",
        "use std::convert::{TryFrom as _, TryInto as _};\n",
        include_str!("scalar.rs"),
        include_str!("pure.rs"),
        include_str!("collections.rs"),
        include_str!("sets.rs"),
        include_str!("maps.rs"),
        include_str!("slices.rs"),
        &sort,
        "pub fn rv_print(text: String) { println!(\"{text}\"); }\n",
        "pub fn rv_stderr(text: String) { eprintln!(\"{text}\"); }\n",
        "}\npub use self::__rustv_prelude::*;\n",
    ]
    .join("\n")
    .replace("pub async fn ", "pub fn ")
}

// Inline the same UTF-8, iterator and decimal implementations as the native
// library. Generated modules also build outside an SDK tree, where relative
// #[path] imports and the runtime crate would be unavailable.
fn text_module() -> String {
    let segments = include_str!("../stdlib/modules/text/text_segments.rs")
        .replace("super::values::", "super::")
        .replace("use rustv_std::", "use super::super::super::");
    let storage = include_str!("../stdlib/modules/text/text_storage.rs");
    let api = include_str!("../stdlib/modules/text.rs")
        .replace("\r\n", "\n")
        .replace(
            "#[path = \"text/text_segments.rs\"]\nmod segments;",
            &format!("mod segments {{\n{segments}\n}}"),
        );
    format!("{api}\nmod host {{\n{storage}\n}}\n")
}

// Share the SDK byte operations, including lazy iterators. Standalone
// callers have no package dependencies or relative source files.
fn bytes_module() -> String {
    let storage = include_str!("../stdlib/modules/bytes/byte_storage.rs");
    let segments = include_str!("../stdlib/modules/bytes/byte_segments.rs")
        .replace("rustv_std::", "super::super::super::")
        .replace("super::search::rustv::", "super::");
    include_str!("../stdlib/modules/bytes.rs")
        .replace("\r\n", "\n")
        .replace("#[path = \"bytes/byte_storage.rs\"]\nmod host;", &format!("mod host {{\n{storage}\n}}"))
        .replace("#[path = \"bytes/byte_segments.rs\"]\nmod segments;", &format!("mod segments {{\n{segments}\n}}"))
        .replace(
            "#[path = \"bytes/byte_search.rs\"]\nmod search;\npub use search::*;",
            "pub type SplitPair = rv_SplitPair;\npub type AsciiRun = rv_AsciiRun;\npub type AsciiRuns = rv_AsciiRuns;",
        )
}

// Shared by standalone, C and borrowed-slice backends. These algorithms
// use only the scalar prelude unless a hosted caller requests fixed64.
#[cfg(not(rv_prebuilt))]
pub(super) use translate_math as math_algorithms;

#[cfg(rv_prebuilt)]
pub(super) fn math_algorithms(with_text: bool) -> Result<&'static str> {
    compiled(if with_text { "@math-text" } else { "@math" })
        .map(|(_, body)| body).ok_or_else(|| "missing embedded math".into())
}

pub(super) fn translate_math(with_text: bool) -> Result<String> {
    let mut libraries = Libraries {
        synchronous: true,
        host_declarations: true,
        ..Default::default()
    };
    let mut inputs = vec![(Path::new("core/math/math.rv"), include_str!("../core/math/math.rv"))];
    inputs.push((Path::new("core/math/elementary.rv"), include_str!("../core/math/elementary.rv")));
    inputs.push((Path::new("core/math/angles.rv"), include_str!("../core/math/angles.rv")));
    if with_text {
        inputs.push((Path::new("core/text/math_text.rv"), include_str!("../core/text/math_text.rv")));
    }
    let mut items = compile_sources(&inputs, &mut libraries)?;
    items.push_str(concat!("\n/*\n", include_str!("../core/math/LICENSE.math.txt"), "*/\n"));
    Ok(format!("\nuse super::super::{{rustv_modules, rv_option_unwrap_or, rv_to_i64, rv_to_int, rv_to_u32, RvAdd, RvInteger}};\n{items}\n"))
}

// Register the same allocation-free RustV helpers for both native ABIs.
pub(super) fn native_algorithms(slices: bool, program: &str) -> Result<String> {
    let mut libraries = Libraries {
        synchronous: true,
        host_declarations: true,
        abi: Some(super::abi::Interface::new(slices)),
        ..Default::default()
    };
    let mut sources = vec![
        (Path::new("core/native/native_fields.rv"), include_str!("../core/native/native_fields.rv")),
        (Path::new("core/native/native_json.rv"), include_str!("../core/native/native_json.rv")),
        (Path::new("core/native/native_checksum.rv"), include_str!("../core/native/native_checksum.rv")),
        (Path::new("core/native/native_boot.rv"), include_str!("../core/native/native_boot.rv")),
        (Path::new("core/native/native_acpi.rv"), include_str!("../core/native/native_acpi.rv")),
        (Path::new("core/native/native_tables.rv"), include_str!("../core/native/native_tables.rv")),
        (Path::new("core/native/native_pci.rv"), include_str!("../core/native/native_pci.rv")),
        (Path::new("core/native/native_frames.rv"), include_str!("../core/native/native_frames.rv")),
        (Path::new("core/native/native_heap.rv"), include_str!("../core/native/native_heap.rv")),
        (Path::new("core/initrd/cpio.rv"), include_str!("../core/initrd/cpio.rv")),
        (Path::new("core/native/native_initrd.rv"), include_str!("../core/native/native_initrd.rv")),
        (Path::new("core/native/native_paging.rv"), include_str!("../core/native/native_paging.rv")),
        (Path::new("core/native/native_fault.rv"), include_str!("../core/native/native_fault.rv")),
        (Path::new("core/native/native_surface.rv"), include_str!("../core/native/native_surface.rv")),
        (Path::new("core/native/native_console.rv"), include_str!("../core/native/native_console.rv")),
        (Path::new("core/native/native_canvas.rv"), include_str!("../core/native/native_canvas.rv")),
        (Path::new("core/native/native_atlas.rv"), include_str!("../core/native/native_atlas.rv")),
        (Path::new("core/native/native_serial.rv"), include_str!("../core/native/native_serial.rv")),
        (Path::new("core/native/native_input.rv"), include_str!("../core/native/native_input.rv")),
        (Path::new("core/native/native_keys.rv"), include_str!("../core/native/native_keys.rv")),
        (Path::new("core/native/native_mouse.rv"), include_str!("../core/native/native_mouse.rv")),
        (Path::new("core/native/native_ata.rv"), include_str!("../core/native/native_ata.rv")),
        (Path::new("core/native/native_io.rv"), include_str!("../core/native/native_io.rv")),
        (Path::new("core/native/native_blocks.rv"), include_str!("../core/native/native_blocks.rv")),
        (Path::new("core/uefi/disk_tables.rv"), include_str!("../core/uefi/disk_tables.rv")),
        (Path::new("core/native/native_partitions.rv"), include_str!("../core/native/native_partitions.rv")),
        (Path::new("core/native/native_gpt.rv"), include_str!("../core/native/native_gpt.rv")),
        (Path::new("core/native/native_work.rv"), include_str!("../core/native/native_work.rv")),
        (Path::new("core/native/native_time.rv"), include_str!("../core/native/native_time.rv")),
        (Path::new("core/native/native_mailbox.rv"), include_str!("../core/native/native_mailbox.rv")),
        (Path::new("core/uefi/fat_tables.rv"), include_str!("../core/uefi/fat_tables.rv")),
        (Path::new("core/native/native_fat.rv"), include_str!("../core/native/native_fat.rv")),
        (Path::new("core/native/native_fat_stream.rv"), include_str!("../core/native/native_fat_stream.rv")),
    ];
    // Keep compression and image code out of unrelated kernels. Native
    // calls and explicit type annotations have canonical paths here.
    // Even a focused contract run instruments the entire native inventory.
    // Include optional bodies so an uncalled entry appears with zero hits.
    let contract = slices && std::env::var_os("RUSTV_CONTRACT_KERNEL").is_some();
    let png = contract || program.contains("native::rv_png_") || program.contains("native::Png");
    let photo = contract || program.contains("native::rv_photo_") || program.contains("native::Photo");
    if png || photo {
        sources.extend([
            (Path::new("core/compression/deflate.rv"), include_str!("../core/compression/deflate.rv")),
            (Path::new("core/compression/inflate.rv"), include_str!("../core/compression/inflate.rv")),
            (Path::new("core/raster/raster_binary.rv"), include_str!("../core/raster/raster_binary.rv")),
        ]);
    }
    let photo_type = if photo {
        sources.extend([
            (Path::new("core/raster/jpeg/raster_jpeg.rv"), include_str!("../core/raster/jpeg/raster_jpeg.rv")),
            (Path::new("core/raster/jpeg/raster_jpeg_dct.rv"), include_str!("../core/raster/jpeg/raster_jpeg_dct.rv")),
            (Path::new("core/raster/jpeg/raster_jpeg_lossless.rv"), include_str!("../core/raster/jpeg/raster_jpeg_lossless.rv")),
            (Path::new("core/raster/jpeg/raster_jpeg_layout.rv"), include_str!("../core/raster/jpeg/raster_jpeg_layout.rv")),
            (Path::new("core/raster/jpeg/raster_jpeg_pixels.rv"), include_str!("../core/raster/jpeg/raster_jpeg_pixels.rv")),
            (Path::new("core/raster/jpeg/raster_jpeg_scan.rv"), include_str!("../core/raster/jpeg/raster_jpeg_scan.rv")),
            (Path::new("core/raster/jpeg/raster_jpeg_tables.rv"), include_str!("../core/raster/jpeg/raster_jpeg_tables.rv")),
            (Path::new("core/raster/webp/raster_vp8.rv"), include_str!("../core/raster/webp/raster_vp8.rv")),
            (Path::new("core/raster/webp/raster_vp8_filter.rv"), include_str!("../core/raster/webp/raster_vp8_filter.rv")),
            (Path::new("core/raster/webp/raster_vp8_frame.rv"), include_str!("../core/raster/webp/raster_vp8_frame.rv")),
            (Path::new("core/raster/webp/raster_vp8_modes.rv"), include_str!("../core/raster/webp/raster_vp8_modes.rv")),
            (Path::new("core/raster/webp/raster_vp8_pixels.rv"), include_str!("../core/raster/webp/raster_vp8_pixels.rv")),
            (Path::new("core/raster/webp/raster_vp8_predict.rv"), include_str!("../core/raster/webp/raster_vp8_predict.rv")),
            (Path::new("core/raster/webp/raster_vp8_tables.rv"), include_str!("../core/raster/webp/raster_vp8_tables.rv")),
            (Path::new("core/raster/webp/raster_vp8_transform.rv"), include_str!("../core/raster/webp/raster_vp8_transform.rv")),
            (Path::new("core/raster/webp/raster_webp.rv"), include_str!("../core/raster/webp/raster_webp.rv")),
            (Path::new("core/raster/webp/raster_webp_lossless.rv"), include_str!("../core/raster/webp/raster_webp_lossless.rv")),
            (Path::new("core/raster/webp/raster_webp_prefix.rv"), include_str!("../core/raster/webp/raster_webp_prefix.rv")),
            (Path::new("core/raster/webp/raster_webp_transform.rv"), include_str!("../core/raster/webp/raster_webp_transform.rv")),
            (Path::new("core/raster/raster_photo_blocks.rv"), include_str!("../core/raster/raster_photo_blocks.rv")),
            (Path::new("core/native/native_photo.rv"), include_str!("../core/native/native_photo.rv")),
        ]);
        "pub type Photo = rv_Photo;"
    } else { "" };
    let png_types = if png {
        sources.extend([
            (Path::new("core/raster/raster_png_blocks.rv"), include_str!("../core/raster/raster_png_blocks.rv")),
            (Path::new("core/native/native_png.rv"), include_str!("../core/native/native_png.rv")),
        ]);
        "pub type Png = rv_Png; pub type PngSpace = rv_PngSpace;"
    } else { "" };
    // The slice contract harness compiles from a frozen tree. Do not
    // attribute code embedded by an older compiler to an edited file.
    let verified = if contract {
        for (path, source) in &sources {
            if fs::read(path).ok().as_deref() != Some(source.as_bytes()) {
                return Err(format!(
                    "embedded kernel differs from {} in the test snapshot. Rebuild the selected compiler",
                    path.display()
                ));
            }
        }
        "// RustV kernel sources verified\n"
    } else {
        ""
    };
    let items = compile_sources(&sources, &mut libraries)?;
    Ok(format!("\n{verified}use super::super::{{rustv_modules, RvPropagate, RvAdd, RvInteger, RvNumber, RvArray, RvSequence, RvWriteIndex}};\n{items}
        pub type Allocation = rv_Allocation;
        pub type HeapStats = rv_HeapStats;
        pub type PageFlags = rv_PageFlags;
        pub type Gate = rv_Gate;
        pub type Fault = rv_Fault;
        pub type PageFault = rv_PageFault;
        pub type Mapping = rv_Mapping;
        pub type PageStats = rv_PageStats;
        pub type BootFile = rv_BootFile;
        pub type AcpiRoot = rv_AcpiRoot;
        pub type AcpiHeader = rv_AcpiHeader;
        pub type ApicInfo = rv_ApicInfo;
        pub type ApicProcessor = rv_ApicProcessor;
        pub type IoApic = rv_IoApic;
        pub type IrqOverride = rv_IrqOverride;
        pub type Ecam = rv_Ecam;
        pub type TableRead = rv_TableRead;
        pub type BootTables = rv_BootTables;
        pub type PciHeader = rv_PciHeader;
        pub type PciBar = rv_PciBar;
        pub type PciWindow = rv_PciWindow;
        pub type PciBridge = rv_PciBridge;
        pub type PciCapability = rv_PciCapability;
        pub type PciMsi = rv_PciMsi;
        pub type PciMsix = rv_PciMsix;
        pub type PciVector = rv_PciVector;
        pub type PciInventory = rv_PciInventory;
        pub type PciLocation = rv_PciLocation;
        pub type Console = rv_Console;
        pub type Canvas = rv_Canvas;
        {png_types}
        {photo_type}
        pub type Atlas = rv_Atlas;
        pub type Sprite = rv_Sprite;
        pub type Point = rv_Point;
        pub type WorkId = rv_WorkId;
        pub type Dispatch = rv_Dispatch;
        pub type WorkInfo = rv_WorkInfo;
        pub type WorkStats = rv_WorkStats;
        pub type MailStats = rv_MailStats;
        pub type Message = rv_Message;
        pub type FatVolume = rv_FatVolume;
        pub type FatEntry = rv_FatEntry;
        pub type Writer = rv_Writer;
        pub type SerialEvent = rv_SerialEvent;
        pub type SerialReply = rv_SerialReply;
        pub type LineState = rv_LineState;
        pub type AtaDrive = rv_AtaDrive;
        pub type AtaEvent = rv_AtaEvent;
        pub type AtaReply = rv_AtaReply;
        pub type BlockRange = rv_BlockRange;
        pub type BlockPart = rv_BlockPart;
        pub type Mbr = rv_Mbr;
        pub type MbrEntry = rv_MbrEntry;
        pub type GptEntry = rv_GptEntry;
        pub type GptDisk = rv_GptDisk;
        pub type GptStep = rv_GptStep;
        pub type FatStep = rv_FatStep;
        pub type FatFile = rv_FatFile;
        pub type FatItem = rv_FatItem;
        pub type Interrupt = rv_Interrupt;
        pub type IoEvent = rv_IoEvent;
        pub type IoReply = rv_IoReply;
        pub type Clock = rv_Clock;
        pub type Period = rv_Period;
        pub type PmTimer = rv_PmTimer;
        pub type Tick = rv_Tick;
        pub type Alarm = rv_Alarm;
        pub type Modifiers = rv_Modifiers;
        pub type KeyEvent = rv_KeyEvent;
        pub type Pointer = rv_Pointer;
        pub type MouseEvent = rv_MouseEvent;
        pub type MouseSample = rv_MouseSample;
        pub type KeySample = rv_KeySample;
        pub type BootInfo = rv_BootInfo;
        pub type MemoryRegion = rv_MemoryRegion;
        pub type FrameStats = rv_FrameStats;
        pub type Surface = rv_Surface;\n"))
}

fn synchronous_values(source: &str) -> String {
    source.replace("use rustv_std::", "use super::super::")
        .replace("async fn ", "fn ")
        .replace("impl AsyncFn(", "impl Fn(")
        .replace(".await", "")
}

// Declare each embedded RustV module once, alongside its host type aliases.
// The frontend can test import names without retaining the source strings.
macro_rules! embedded_modules {
    ($($name:literal => $types:expr),* $(,)?) => {
        pub(super) fn supports(name: &str) -> bool {
            matches!(name, "math" $(| $name)*)
        }

        const EMBEDDED: &[(&str, &str, &str)] = &[
            $(($name, include_str!(concat!("../core/", $name, "/", $name, ".rv")), $types)),*
        ];
    };
}

embedded_modules! {
    "algorithms" => "",
    "editing" => include_str!("../stdlib/modules/types/editing_types.rs"),
    "encoding" => "",
    "error" => include_str!("../stdlib/modules/error_host.rs"),
    "geo" => include_str!("../stdlib/modules/types/geo_types.rs"),
    "graph" => include_str!("../stdlib/modules/types/graph_types.rs"),
    "grid" => include_str!("../stdlib/modules/types/grid_types.rs"),
    "bytes" => "",
    "binary" => include_str!("../stdlib/modules/types/binary_types.rs"),
    "collections" => include_str!("../stdlib/modules/types/collections_types.rs"),
    "history" => include_str!("../stdlib/modules/types/history_types.rs"),
    "iter" => include_str!("../stdlib/modules/types/iter_types.rs"),
    "matrix" => include_str!("../stdlib/modules/types/matrix_types.rs"),
    "initrd" => include_str!("../stdlib/modules/types/initrd_types.rs"),
    "physics" => include_str!("../stdlib/modules/types/physics_types.rs"),
    "autodiff" => include_str!("../stdlib/modules/types/autodiff_types.rs"),
    "safetensors" => include_str!("../stdlib/modules/types/safetensors_types.rs"),
    "multipart" => include_str!("../stdlib/modules/types/multipart_types.rs"),
    "sse" => include_str!("../stdlib/modules/types/sse_types.rs"),
    "packed" => include_str!("../stdlib/modules/types/packed_types.rs"),
    "sensors" => include_str!("../stdlib/modules/types/sensors_types.rs"),
    "datagrid" => include_str!("../stdlib/modules/types/datagrid_types.rs"),
    "tokenizer" => include_str!("../stdlib/modules/types/tokenizer_types.rs"),
    "transformer" => include_str!("../stdlib/modules/types/transformer_types.rs"),
    "http_stream" => include_str!("../stdlib/modules/types/http_stream_types.rs"),
    "dsp" => include_str!("../stdlib/modules/types/dsp_types.rs"),
    "plot" => include_str!("../stdlib/modules/types/plot_types.rs"),
    "strokes" => include_str!("../stdlib/modules/types/strokes_types.rs"),
    "vision" => include_str!("../stdlib/modules/types/vision_types.rs"),
    "atlas" => include_str!("../stdlib/modules/types/atlas_types.rs"),
    "fat" => include_str!("../stdlib/modules/types/fat_types.rs"),
    "disk" => include_str!("../stdlib/modules/types/disk_types.rs"),
    "buffer" => include_str!("../stdlib/modules/types/buffer_types.rs"),
    "elf" => include_str!("../stdlib/modules/types/elf_types.rs"),
    "pe" => include_str!("../stdlib/modules/types/pe_types.rs"),
    "uefi" => include_str!("../stdlib/modules/types/uefi_types.rs"),
    "arduino" => include_str!("../stdlib/modules/types/arduino_types.rs"),
    "firmware" => include_str!("../stdlib/modules/types/firmware_types.rs"),
    "source" => include_str!("../stdlib/modules/types/source_types.rs"),
    "modbus" => include_str!("../stdlib/modules/types/modbus_types.rs"),
    "mqtt" => include_str!("../stdlib/modules/types/mqtt_types.rs"),
    "wire" => include_str!("../stdlib/modules/types/wire_types.rs"),
    "devices" => include_str!("../stdlib/modules/types/devices_types.rs"),
    "html" => include_str!("../stdlib/modules/types/html_types.rs"),
    "webapp" => include_str!("../stdlib/modules/types/webapp_types.rs"),
    "ui" => include_str!("../stdlib/modules/types/ui_types.rs"),
    "layout" => include_str!("../stdlib/modules/types/layout_types.rs"),
    "forms" => include_str!("../stdlib/modules/types/forms_types.rs"),
    "navigation" => include_str!("../stdlib/modules/types/navigation_types.rs"),
    "neural" => include_str!("../stdlib/modules/types/neural_types.rs"),
    "tensor" => include_str!("../stdlib/modules/types/tensor_types.rs"),
    "music" => include_str!("../stdlib/modules/types/music_types.rs"),
    "numeric" => include_str!("../stdlib/modules/types/numeric_types.rs"),
    "option" => "",
    "pcm" => include_str!("../stdlib/modules/types/pcm_types.rs"),
    "random" => "",
    "ranges" => include_str!("../stdlib/modules/types/ranges_types.rs"),
    "resample" => include_str!("../stdlib/modules/types/resample_types.rs"),
    "result" => "",
    "seq" => include_str!("../stdlib/modules/types/seq_types.rs"),
    "stats" => include_str!("../stdlib/modules/types/stats_types.rs"),
    "text" => include_str!("../stdlib/modules/types/text_types.rs"),
    "tracing" => include_str!("../stdlib/modules/types/tracing_types.rs"),
    "tween" => "",
    "unicode" => "",
    "url" => "pub type Ip = rv_Ip;\npub type Network = rv_Network;\n",
}

// A RustV library can import other libraries. Follow their declarations
// until no import is new. Compile each module once, including self-imports
// for host functions. Emit by registry order, never by hash iteration.
fn compile_imports(
    imports: &mut HashSet<String>,
    mut remember: impl FnMut(&'static str, &HashSet<String>),
) -> Result<HashMap<&'static str, String>> {
    let mut modules = HashMap::new();
    loop {
        let before = imports.len();
        for &(name, source, _) in EMBEDDED {
            if !imports.contains(name) || modules.contains_key(name) {
                continue;
            }
            let filename = format!("core/{name}/{name}.rv");
            let mut dependencies = Libraries {
                synchronous: true,
                host_declarations: true,
                ..Default::default()
            };
            let mut inputs = vec![(Path::new(&filename), source)];
            if name == "tracing" {
                inputs.push((Path::new("core/json/json_string.rv"), include_str!("../core/json/json_string.rv")));
            }
            if name == "url" {
                inputs.push((Path::new("core/url/url_address.rv"), include_str!("../core/url/url_address.rv")));
            }
            if name == "stats" {
                inputs.push((Path::new("core/stats/stats_series.rv"), include_str!("../core/stats/stats_series.rv")));
            }
            if name == "error" {
                inputs.push((Path::new("core/runtime/error_context.rv"), include_str!("../core/runtime/error_context.rv")));
            }
            if matches!(name, "bytes" | "text") {
                inputs.push((Path::new("core/bytes/byte_search.rv"), include_str!("../core/bytes/byte_search.rv")));
            }
            if name == "text" {
                let source = Path::new("core/text/text_case.rv");
                inputs.push((source, include_str!("../core/text/text_case.rv")));
                inputs.push((Path::new("core/text/text_views.rv"), include_str!("../core/text/text_views.rv")));
                inputs.push((Path::new("core/text/text_segments.rv"), include_str!("../core/text/text_segments.rv")));
                inputs.push((Path::new("core/text/text_ranges.rv"), include_str!("../core/text/text_ranges.rv")));
                inputs.push((Path::new("core/text/text_storage.rv"), include_str!("../core/text/text_storage.rv")));
                inputs.push((Path::new("core/text/decimal.rv"), include_str!("../core/text/decimal.rv")));
                inputs.push((Path::new("core/text/decimal_shortest.rv"), include_str!("../core/text/decimal_shortest.rv")));
                inputs.push((Path::new("core/text/text_decimal.rv"), include_str!("../core/text/text_decimal.rv")));
                dependencies.assets = super::assets::Assets::bundled(
                    source,
                    "unicode_case.bin",
                    include_bytes!("../core/text/unicode_case.bin"),
                );
            }
            if name == "bytes" {
                inputs.push((Path::new("core/bytes/byte_runs.rv"), include_str!("../core/bytes/byte_runs.rv")));
                inputs.push((Path::new("core/bytes/byte_segments.rv"), include_str!("../core/bytes/byte_segments.rv")));
                inputs.push((Path::new("core/bytes/utf8_decode.rv"), include_str!("../core/bytes/utf8_decode.rv")));
            }
            if name == "tensor" {
                inputs.push((Path::new("core/tensor/tensor_quantized.rv"), include_str!("../core/tensor/tensor_quantized.rv")));
                inputs.push((Path::new("core/tensor/tensor_spatial.rv"), include_str!("../core/tensor/tensor_spatial.rv")));
                inputs.push((Path::new("core/tensor/tensor_views.rv"), include_str!("../core/tensor/tensor_views.rv")));
                inputs.push((Path::new("core/tensor/tensor_sparse.rv"), include_str!("../core/tensor/tensor_sparse.rv")));
            }
            if name == "autodiff" {
                inputs.push((Path::new("core/tensor/autodiff_ops.rv"), include_str!("../core/tensor/autodiff_ops.rv")));
                inputs.push((Path::new("core/tensor/autodiff_recurrent.rv"), include_str!("../core/tensor/autodiff_recurrent.rv")));
            }
            if name == "disk" {
                inputs.push((Path::new("core/uefi/disk_tables.rv"), include_str!("../core/uefi/disk_tables.rv")));
            }
            if name == "fat" {
                inputs.push((Path::new("core/uefi/fat_tables.rv"), include_str!("../core/uefi/fat_tables.rv")));
            }
            if name == "uefi" {
                inputs.push((Path::new("core/uefi/uefi_serial.rv"), include_str!("../core/uefi/uefi_serial.rv")));
                inputs.push((Path::new("core/uefi/uefi_ata.rv"), include_str!("../core/uefi/uefi_ata.rv")));
                inputs.push((Path::new("core/uefi/uefi_io.rv"), include_str!("../core/uefi/uefi_io.rv")));
                inputs.push((Path::new("core/uefi/uefi_timer.rv"), include_str!("../core/uefi/uefi_timer.rv")));
                inputs.push((Path::new("core/uefi/uefi_events.rv"), include_str!("../core/uefi/uefi_events.rv")));
                inputs.push((Path::new("core/uefi/uefi_fault.rv"), include_str!("../core/uefi/uefi_fault.rv")));
                inputs.push((Path::new("core/uefi/uefi_link.rv"), include_str!("../core/uefi/uefi_link.rv")));
            }
            if name == "forms" {
                inputs.push((Path::new("core/forms/forms_review.rv"), include_str!("../core/forms/forms_review.rv")));
            }
            if name == "datagrid" {
                inputs.push((Path::new("core/datagrid/datagrid_edits.rv"), include_str!("../core/datagrid/datagrid_edits.rv")));
            }
            if name == "webapp" {
                inputs.push((Path::new("core/webapp/webapp_service.rv"), include_str!("../core/webapp/webapp_service.rv")));
                inputs.push((Path::new("core/json/json_string.rv"), include_str!("../core/json/json_string.rv")));
            }
            if name == "ui" {
                inputs.push((Path::new("core/ui/ui_view.rv"), include_str!("../core/ui/ui_view.rv")));
                inputs.push((Path::new("core/ui/ui_overlay.rv"), include_str!("../core/ui/ui_overlay.rv")));
                inputs.push((Path::new("core/ui/ui_canvas.rv"), include_str!("../core/ui/ui_canvas.rv")));
                inputs.push((Path::new("core/ui/ui_input.rv"), include_str!("../core/ui/ui_input.rv")));
            }
            if name == "initrd" {
                inputs.push((Path::new("core/initrd/cpio.rv"), include_str!("../core/initrd/cpio.rv")));
            }
            if name == "sensors" {
                inputs.push((Path::new("core/arduino/sensors_trace.rv"), include_str!("../core/arduino/sensors_trace.rv")));
            }
            if name == "physics" {
                inputs.push((Path::new("core/physics/physics_contacts.rv"), include_str!("../core/physics/physics_contacts.rv")));
                inputs.push((Path::new("core/physics/physics_solver.rv"), include_str!("../core/physics/physics_solver.rv")));
            }
            if name == "http_stream" {
                inputs.push((Path::new("core/time/calendar.rv"), include_str!("../core/time/calendar.rv")));
                inputs.push((Path::new("core/time/utc.rv"), include_str!("../core/time/utc.rv")));
                inputs.push((Path::new("core/http/http_date.rv"), include_str!("../core/http/http_date.rv")));
                inputs.push((Path::new("core/http/http_content.rv"), include_str!("../core/http/http_content.rv")));
                inputs.push((Path::new("core/http/http_response.rv"), include_str!("../core/http/http_response.rv")));
                inputs.push((Path::new("core/http/http_tus.rv"), include_str!("../core/http/http_tus.rv")));
            }
            if name == "encoding" {
                inputs.push((Path::new("core/bytes/utf8_decode.rv"), include_str!("../core/bytes/utf8_decode.rv")));
                inputs.push((Path::new("core/bytes/utf8_text.rv"), include_str!("../core/bytes/utf8_text.rv")));
                inputs.push((Path::new("core/bytes/encoding_sync.rv"), include_str!("../core/bytes/encoding_sync.rv")));
            }
            if name == "random" {
                inputs.push((Path::new("core/random/random_draw.rv"), include_str!("../core/random/random_draw.rv")));
                inputs.push((Path::new("core/random/seeded.rv"), include_str!("../core/random/seeded.rv")));
            }
            if name == "arduino" {
                dependencies.assets = super::assets::Assets::bundled(
                    Path::new("core/arduino/arduino.rv"),
                    "avr_settings.rv",
                    include_bytes!("../core/arduino/avr_settings.rv"),
                );
                inputs.push((Path::new("core/arduino/arduino_records.rv"), include_str!("../core/arduino/arduino_records.rv")));
                inputs.push((Path::new("core/arduino/arduino_blocks.rv"), include_str!("../core/arduino/arduino_blocks.rv")));
                inputs.push((Path::new("core/arduino/arduino_control.rv"), include_str!("../core/arduino/arduino_control.rv")));
                inputs.push((Path::new("core/arduino/arduino_avr.rv"), include_str!("../core/arduino/arduino_avr.rv")));
            }
            if name == "source" {
                inputs.push((Path::new("compiler/scanner.rv"), include_str!("../compiler/scanner.rv")));
                inputs.push((Path::new("compiler/integers.rv"), include_str!("../compiler/integers.rv")));
                inputs.push((Path::new("compiler/escapes.rv"), include_str!("../compiler/escapes.rv")));
                inputs.push((Path::new("compiler/names.rv"), include_str!("../compiler/names.rv")));
            }
            if name == "music" {
                inputs.push((Path::new("core/music/notes.rv"), include_str!("../core/music/notes.rv")));
            }
            let mut items = compile_sources(&inputs, &mut dependencies)?;
            dependencies.assets.append(&mut items, true);
            if name == "text" {
                items.push_str(concat!("\n/*\n", include_str!("../core/unicode/LICENSE.unicode.txt"), "*/\n"));
            }
            remember(name, &dependencies.standard);
            modules.insert(name, items);
            imports.extend(dependencies.standard);
        }
        if before == imports.len() {
            return Ok(modules);
        }
    }
}

// Only the bootstrap reads and translates the SDK sources for each
// import. A staged driver includes an immutable snapshot from that exact
// build. Generate from source on every stage so the bootstrap comparison
// still exercises the full frontend and can catch a stale declaration.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn embedded_image() -> Result<String> {
    use std::fmt::Write as _;
    let mut imports = EMBEDDED.iter().map(|&(name, _, _)| name.to_owned()).collect();
    let mut graph = std::collections::BTreeMap::new();
    let mut bodies = compile_imports(&mut imports, |name, dependencies| {
        graph.insert(name, dependencies.clone());
    })?;
    let (lantern, libraries) = lantern_source()?;
    graph.insert("@lantern", libraries);
    bodies.insert("@lantern", lantern);
    for (key, needs_text) in [("@math", false), ("@math-text", true)] {
        graph.insert(key, HashSet::new());
        bodies.insert(key, translate_math(needs_text)?);
    }
    // Encode all three fields as string literals. Source text and even
    // quotes in generated output stay data until a program imports them.
    let mut table = String::from("&[\n");
    for (name, dependencies) in graph {
        let mut deps: Vec<_> = dependencies.into_iter().collect();
        deps.sort_unstable();
        writeln!(table, "({name:?}, &{deps:?}, {:?}),", bodies[name]).unwrap();
    }
    table.push_str("]\n");
    Ok(table)
}

#[cfg(rv_prebuilt)]
fn compiled(name: &str) -> Option<(&'static [&'static str], &'static str)> {
    static IMAGE: &[(&str, &[&str], &str)] = include!(env!("RUSTV_SDK_IMAGE_RS"));
    let index = IMAGE.binary_search_by(|entry| entry.0.cmp(name)).ok()?;
    let (_, dependencies, body) = IMAGE[index];
    Some((dependencies, body))
}

#[cfg(rv_prebuilt)]
fn prebuilt_imports(imports: &mut HashSet<String>) -> Result<HashMap<&'static str, &'static str>> {
    if imports.is_empty() { return Ok(HashMap::new()); }
    use super::scanner::{rv_embedded_imports, RvList};
    let roots = RvList::new(imports.drain().collect());
    imports.extend(rv_embedded_imports(roots, |name| {
        let dependencies = compiled(&name).map_or(&[][..], |(deps, _)| deps);
        RvList::new(dependencies.iter().map(|&dep| dep.to_owned()).collect())
    }).into_vec());
    let mut modules = HashMap::new();
    for &(name, _, _) in EMBEDDED {
        if imports.contains(name) {
            let (_, body) = compiled(name).ok_or_else(|| format!("missing embedded module {name}"))?;
            modules.insert(name, body);
        }
    }
    Ok(modules)
}

fn lantern_source() -> Result<(String, HashSet<String>)> {
    let mut core = Libraries {
        synchronous: true,
        ..Default::default()
    };
    let code = compile_sources(
        &[
            (Path::new("core/lantern/lantern_math.rv"), include_str!("../core/lantern/lantern_math.rv")),
            (Path::new("core/lantern/lantern_collision.rv"), include_str!("../core/lantern/lantern_collision.rv")),
            (Path::new("core/lantern/lantern_rect.rv"), include_str!("../core/lantern/lantern_rect.rv")),
            (Path::new("core/lantern/lantern_camera.rv"), include_str!("../core/lantern/lantern_camera.rv")),
            (Path::new("core/lantern/lantern_grid.rv"), include_str!("../core/lantern/lantern_grid.rv")),
            (Path::new("core/lantern/lantern_mesh.rv"), include_str!("../core/lantern/lantern_mesh.rv")),
            (Path::new("core/lantern/lantern_movement.rv"), include_str!("../core/lantern/lantern_movement.rv")),
            (Path::new("core/lantern/lantern_clock.rv"), include_str!("../core/lantern/lantern_clock.rv")),
            (Path::new("core/lantern/lantern_animation.rv"), include_str!("../core/lantern/lantern_animation.rv")),
            (Path::new("core/lantern/lantern_scene.rv"), include_str!("../core/lantern/lantern_scene.rv")),
            (Path::new("core/lantern/lantern_motion.rv"), include_str!("../core/lantern/lantern_motion.rv")),
            (Path::new("core/lantern/lantern_terrain.rv"), include_str!("../core/lantern/lantern_terrain.rv")),
            (Path::new("core/lantern/lantern_rhythm.rv"), include_str!("../core/lantern/lantern_rhythm.rv")),
            (Path::new("core/lantern/lantern_burst.rv"), include_str!("../core/lantern/lantern_burst.rv")),
            (Path::new("core/lantern/lantern_sparks.rv"), include_str!("../core/lantern/lantern_sparks.rv")),
        ],
        &mut core,
    )?;
    Ok((code, core.standard))
}

pub(super) fn module(items: &str, libraries: &Libraries, executable: bool) -> Result<String> {
    // RustV's explicit returns, expression precedence and decimal notation
    // survive lowering. Exempt only the generated module from style checks.
    let mut code = if libraries.inline { String::new() } else { String::from(
        "#[allow(unused, nonstandard_style)]\n\
         #[allow(clippy::style, clippy::complexity, clippy::excessive_precision)]\n\
         #[forbid(unsafe_code)]\npub mod rustv {\n",
    ) };
    if libraries.has_host_functions {
        code.push_str("use super::host;\n");
    }
    if let Runtime::Import(owner) = &libraries.sync_runtime {
        // Import the runtime itself. A glob of the owner would also
        // introduce the owner's program functions and record types.
        if libraries.lantern || libraries.standard.contains("engine") || libraries.standard.contains("native") {
            return Err("a shared consumer does not support Lantern or native ABI imports".into());
        }
        code.push_str("use std::convert::{TryFrom as _, TryInto as _};\n");
        code.push_str(&format!("pub use {owner}::__rustv_prelude::*;\n"));
        code.push_str("mod rustv_modules {\n");
        // The host binding belongs to this module. All library imports
        // must exist in the owner even when used only in a signature.
        let mut imports: Vec<_> = libraries.standard.iter().collect();
        imports.sort_unstable();
        for name in imports {
            if name == "host" {
                code.push_str("pub(super) use super::super::host;\n");
            } else {
                code.push_str(&format!("pub(super) use {owner}::rustv_modules::{name};\n"));
            }
        }
        code.push_str("}\n");
        code.push_str(items);
        code.push_str("\n}\n");
        return Ok(code);
    }
    let export = libraries.sync_runtime == Runtime::Export;
    code.push_str(&support(export));
    if export {
        code.push_str("\n#[doc(hidden)]\npub(crate) mod rustv_modules {\n");
    } else {
        code.push_str("\nmod rustv_modules {\n");
    }
    // No C layout is involved here. Keep the slice implementation and
    // lifetimes identical to the exported --slices adapters.
    if libraries.standard.contains("native") {
        code.push_str("pub mod native {\nuse std::convert::TryFrom as _;\n");
        code.push_str(include_str!("abi_slices.rs"));
        code.push_str(include_str!("abi_bytes.rs"));
        code.push_str(include_str!("abi_arrays.rs"));
        code.push_str(&native_algorithms(true, items)?);
        code.push_str("\n}\n");
    }
    let mut imports = libraries.standard.clone();
    let lantern = if libraries.lantern {
        #[cfg(rv_prebuilt)]
        let code = {
            let (deps, code) = compiled("@lantern").ok_or("missing embedded Lantern")?;
            imports.extend(deps.iter().map(|&dep| dep.to_owned()));
            code
        };
        #[cfg(not(rv_prebuilt))]
        let code = {
            let (code, deps) = lantern_source()?;
            imports.extend(deps);
            code
        };
        Some(code)
    } else { None };
    // Check the emitted program and its Lantern helpers after read
    // lowering. The transitive module walk can still add text.
    let direct = imports.contains("text");
    let math = imports.contains("math");
    if direct || math {
        let uses = |name: &str| items.contains(name)
            || lantern.as_ref().is_some_and(|source| source.contains(name));
        let references = || uses("rustv_modules::text::");
        let formats = || uses("rustv_modules::math::rv_fixed64");
        #[cfg(rv_scanner)]
        let needed = super::scanner::rv_needs_text(export, direct, math, references, formats);
        #[cfg(not(rv_scanner))]
        let needed = (direct && (export || references())) || (math && (export || formats()));
        if needed && !direct {
            imports.insert("text".to_owned());
        } else if !needed && direct {
            imports.remove("text");
        }
    }
    #[cfg(rv_prebuilt)]
    let mut embedded = prebuilt_imports(&mut imports)?;
    #[cfg(not(rv_prebuilt))]
    let mut embedded = compile_imports(&mut imports, |_, _| {})?;
    let text = imports.contains("text");
    let bytes = imports.contains("bytes");
    if text || bytes {
        code.push_str("use super::RvList;\n");
    }
    for &(name, _, types) in EMBEDDED {
        let Some(items) = embedded.remove(name) else { continue };
        code.push_str(&format!(
            "pub mod {name} {{ use super::super::{{__rustv_prelude::*, rustv_modules}};\n"
        ));
        // Keep the inner docs of the host helpers inside their own module.
        if name == "error" {
            code.push_str("mod host {\nuse super::*;\ntype NativeCause = ();\n");
            code.push_str(types);
            code.push_str("\n}\npub use self::host::{here, trace, Error};\n");
            code.push_str("pub type Location = rv_Location;\n");
        } else if name == "stats" {
            code.push_str(types);
            code.push_str("pub type Line = rv_Line;\n");
        } else if name == "text" {
            code.push_str(&text_module());
            code.push_str(types);
            code.push_str("\nuse std::convert::{TryFrom as _, TryInto as _};\n");
        } else if name == "bytes" {
            code.push_str(&bytes_module());
        } else if matches!(name, "iter" | "seq") {
            code.push_str(&synchronous_values(types));
        } else {
            code.push_str(types);
        }
        code.push_str(&items);
        code.push_str("\n}\n");
    }
    if imports.contains("math") {
        code.push_str("pub mod math {\n");
        code.push_str(&synchronous_values(include_str!("../stdlib/modules/math.rs")));
        code.push_str(&math_algorithms(text)?);
        code.push_str("\nuse std::convert::TryFrom as _;\n");
        code.push_str("\n}\n");
    }
    if libraries.standard.contains("host") {
        code.push_str("pub(super) use super::super::host;\n");
    }
    if libraries.standard.contains("engine") {
        code.push_str("pub use super::engine;\n");
    }
    code.push_str("}\n");
    if libraries.standard.contains("native") {
        code.push_str("pub use self::rustv_modules::native;\n");
    }
    if let Some(math) = lantern {
        code.push_str("pub mod lantern { use super::{__rustv_prelude::*, rustv_modules};\n");
        code.push_str(&math);
        code.push_str("\n}\n");
    }
    if libraries.standard.contains("engine") {
        code.push_str("pub mod engine {\n");
        code.push_str(include_str!("../native/engine.rs"));
        code.push_str(include_str!("../native/canvas.rs"));
        code.push_str("\n}\n");
    }
    code.push_str(items);
    if executable {
        code.push_str(include_str!("exit_status.rs"));
        code.push_str("pub fn entry() -> std::process::ExitCode { rv_main().exit_status() }\n");
    }
    if !libraries.inline { code.push_str("\n}\n"); }
    Ok(code)
}

/// Application-owned Rust participates only when the caller explicitly
/// selects a host source file. The ordinary source importer stays separate.
pub(super) fn application(host: &Path, module: &str) -> Result<String> {
    let path = host
        .canonicalize()
        .map_err(|e| format!("{}: {e}", host.display()))?;
    let path = path.to_str().ok_or("host source path must be UTF-8")?;
    Ok(format!(
        "include!({path:?});\n{module}\nfn main() -> std::process::ExitCode {{ rustv::entry() }}\n"
    ))
}

fn library(backend: &mut Command, name: &str, file: &Path) -> Result<()> {
    if !file.is_file() {
        return Err(format!("missing native host library {}", file.display()));
    }
    let mut argument = std::ffi::OsString::from(format!("{name}="));
    argument.push(file);
    backend.arg("--extern").arg(argument);
    Ok(())
}

pub(super) fn link(backend: &mut Command, sdk: &Path, tests: bool) -> Result<()> {
    let visual = super::lantern_target(sdk, "lantern-engine");
    let engine = visual.join("liblantern_engine.rlib");
    if !engine.is_file() {
        return Err("a native game host requires the Lantern SDK. Check rustv1 --lantern and rustv1 --sdl".into());
    }
    let revision = fs::read_to_string(visual.join("REVISION"))
        .map_err(|e| format!("missing LanternEngine revision: {e}"))?;
    let revision = revision.trim();
    if revision.len() != 40 || !revision.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid LanternEngine revision".into());
    }
    backend
        .arg("--cfg")
        .arg(format!("rustv_lantern_revision={revision:?}"))
        .env("RUSTV_LANTERN_REVISION", revision);
    if tests {
        backend.arg("--test");
    }
    backend.args(["--cfg", "rustv_host"]).arg("-L").arg(&visual);
    library(backend, "lantern_engine", &engine)?;
    // Textures and frame captures use the engine's embedded RustV codecs.
    let name = "sdl3_sys";
    let mut file = None;
    for entry in fs::read_dir(&visual).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.file_name().to_str().is_some_and(|n| valid_library(n, name))
            && file.replace(entry.path()).is_some()
        {
            return Err(format!("ambiguous LanternEngine library {name}"));
        }
    }
    library(backend, name, &file.ok_or_else(|| format!("missing LanternEngine library {name}"))?)?;
    // The portable game component contains SDL and Lantern. The full SDK
    // also exposes its RustV HTTP client and the host serialization libraries.
    if cfg!(portable_sdk) {
        return Ok(());
    }
    backend.arg("-L").arg(sdk).arg("-L").arg(sdk.join("stdlib-deps"));
    library(backend, "rustv_std", &sdk.join("librustv_std.rlib"))?;
    library(backend, "rustv_modules", &sdk.join("librustv_modules.rlib"))?;
    let libraries = fs::read_to_string(sdk.join("packages/host-libraries.txt"))
        .map_err(|e| format!("missing native host library manifest: {e}"))?;
    let mut required = std::collections::BTreeSet::from(["serde", "serde_json", "url"]);
    for line in libraries.lines() {
        let (name, file) = line
            .split_once(' ')
            .ok_or("invalid native host library manifest")?;
        if !required.remove(name) || !valid_library(file, name) {
            return Err(format!("invalid native host library {name}"));
        }
        library(backend, name, &sdk.join("stdlib-deps").join(file))?;
    }
    if !required.is_empty() {
        return Err("incomplete native host library manifest".into());
    }
    Ok(())
}

fn valid_library(file: &str, name: &str) -> bool {
    file.strip_prefix(&format!("lib{name}-"))
        .and_then(|n| n.strip_suffix(".rlib"))
        .is_some_and(|hash| !hash.is_empty() && hash.bytes().all(|b| b.is_ascii_hexdigit()))
}
