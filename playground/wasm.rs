// SPDX-License-Identifier: GPL-3.0-only
//! Compile the actual RustV front end and selected stateless SDK operations to
//! wasm32-unknown-unknown. Each execution uses a fresh instance with no imports.
#![deny(unsafe_op_in_unsafe_fn)]
#![allow(dead_code, unexpected_cfgs)]

extern crate self as rustv_std;
use std::sync::Arc;

mod bridge;
#[path = "../native/clips.rs"]
mod clips;
#[path = "../native/light_pass.rs"]
mod light_pass;
mod frontend;
#[path = "../native/polygons.rs"]
mod polygons;
#[path = "../stdlib/modules/seeded.rs"]
mod seeded;
use seeded as random;
#[path = "../stdlib/modules/ip.rs"]
mod ip;
#[path = "../stdlib/modules/regex_text.rs"]
mod regex_text;
#[path = "../stdlib/modules/math_values.rs"]
mod math;
#[path = "../native/replay_format.rs"]
mod replay_format;

pub mod prelude {
    pub use super::*;
    pub type TaskFuture<T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send>>;
}

// A browser program already runs on a dedicated, disposable Web Worker.
// These in-memory library calls require neither blocking I/O nor a scheduler.
pub async fn worker<T>(work: impl FnOnce() -> T) -> T {
    work()
}

include!("../bootstrap/value_types.rs");
rustv_value_types!(list, map);
include!("../bootstrap/collections.rs");
include!("../bootstrap/maps.rs");
include!("../bootstrap/sets.rs");
include!("../bootstrap/sorting.rs");
include!("../bootstrap/scalar.rs");
include!("../bootstrap/pure.rs");
include!("../bootstrap/slices.rs");
include!("../bootstrap/texture.rs");

#[path = "../stdlib/modules/seq.rs"]
mod seq;
#[allow(non_camel_case_types, non_snake_case, unused_imports, unused_parens, unused_braces)]
mod grid {
    use super::*;
    use crate as rustv_modules;
    include!("../build/grid.rs");
}

#[allow(non_camel_case_types, non_snake_case, unused_imports, unused_parens, unused_braces)]
mod art {
    use super::*;
    use crate as rustv_modules;
    include!("../build/lantern_art.rs");
}

// The CLI help renderer measures display columns on both targets.
mod unicode {
    #[allow(unused, nonstandard_style)]
    #[forbid(unsafe_code)]
    pub(crate) mod shared {
        include!(concat!(env!("RUSTV_CORE_DIR"), "/unicode_text.rs"));
        pub(crate) use self::rustv::rustv_modules::text as text_values;
        pub(crate) use self::rustv::*;
    }

    pub async fn rv_width(value: String) -> u64 {
        shared::rv_width(value)
    }
}

#[path = "../stdlib/modules/cli.rs"]
mod cli;
#[allow(unused_imports)]
#[path = "../stdlib/modules/bytes.rs"]
mod byte_ops;
use byte_ops as bytes;

#[allow(non_camel_case_types, non_snake_case, unused_parens, unused_braces)]
mod encoding {
    pub(super) mod digests {
        include!(concat!(env!("RUSTV_CORE_DIR"), "/digests.rs"));
    }
    use super::*;
    use crate as rustv_modules;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/encoding.rs"));
}
#[path = "../stdlib/modules/color.rs"]
mod color;
#[allow(unused_imports)]
#[path = "../stdlib/modules/csv_format.rs"]
mod csv_format;
#[path = "../stdlib/modules/docopt.rs"]
mod docopt;
#[path = "../stdlib/modules/stats.rs"]
mod stats;
#[path = "../stdlib/modules/storage.rs"]
mod storage;
#[allow(unused_imports)]
#[path = "../stdlib/modules/text_values.rs"]
mod text_ops;
use text_ops as text;
#[path = "../stdlib/modules/hash.rs"]
mod hash;
#[path = "../stdlib/modules/qr.rs"]
mod qr;
#[path = "../stdlib/modules/raster.rs"]
mod raster;
#[path = "../stdlib/modules/sdl.rs"]
mod sdl;
// The TOML editor consumes the compact JSON representation on both targets.
mod json {
    pub type Value = serde_json::Value;

    pub async fn rv_is_null(value: Value) -> bool {
        value.is_null()
    }

    pub async fn rv_encode(value: Value) -> String {
        value.to_string()
    }
}
#[path = "../stdlib/modules/toml.rs"]
mod settings;
#[path = "../stdlib/modules/uuid.rs"]
mod identifiers;
