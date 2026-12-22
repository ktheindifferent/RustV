// SPDX-License-Identifier: GPL-3.0-only
//! Colors for terminal output, textures and Lantern frames. Keep the source
//! color until conversion to a specific display format is requested.
use super::RvList;
include!(concat!(env!("RUSTV_CORE_DIR"), "/color.rs"));

/// Equality uses displayed RGB bytes but keeps the original alpha.
#[derive(Clone, Copy)]
pub struct Value(rustv::rv_Value);

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        rustv::rv__equal(self.0, other.0)
    }
}

impl std::fmt::Debug for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let rgb = rustv::rv_format(self.0, "rgb".to_string(), true).map_err(|_| std::fmt::Error)?;
        write!(f, "Color::from_{rgb}")
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let v = self.0;
        write!(f, "hsl({}, {}, {})", v.p_h, v.p_s, v.p_l)
    }
}

pub async fn rv_parse(text: String) -> Result<Value, String> {
    rustv::rv_parse(text).map(Value)
}

pub async fn rv_rgb(red: u64, green: u64, blue: u64) -> Value {
    Value(rustv::rv_rgb(red, green, blue))
}

pub async fn rv_gray(lightness: f64) -> Value {
    Value(rustv::rv_gray(lightness))
}

pub async fn rv_from_rgb(rgb: u64) -> Value {
    Value(rustv::rv_from_rgb(rgb))
}

pub async fn rv_from_rgba(rgba: u64) -> Value {
    Value(rustv::rv_from_rgba(rgba))
}

pub async fn rv_packed(value: Value) -> u64 {
    rustv::rv_packed(value.0)
}

pub async fn rv_packed_rgba(value: Value) -> u64 {
    rustv::rv_packed_rgba(value.0)
}

pub type Components = rustv::rv_Components;

pub async fn rv_components(value: Value, space: String) -> Result<Components, String> {
    rustv::rv_components(value.0, space)
}

pub async fn rv_make(space: String, x: f64, y: f64, z: f64, alpha: f64) -> Result<Value, String> {
    rustv::rv_make(space, x, y, z, alpha).map(Value)
}

pub async fn rv_hex(value: Value) -> String {
    rustv::rv_hex(value.0)
}

pub async fn rv_format(value: Value, space: String, compact: bool) -> Result<String, String> {
    rustv::rv_format(value.0, space, compact)
}

pub async fn rv_luminance(value: Value) -> f64 {
    rustv::rv_luminance(value.0)
}
pub async fn rv_brightness(value: Value) -> f64 {
    rustv::rv_brightness(value.0)
}
pub async fn rv_contrast(first: Value, second: Value) -> f64 {
    rustv::rv_contrast(first.0, second.0)
}
pub async fn rv_text_color(background: Value) -> Value {
    Value(rustv::rv_text_color(background.0))
}
pub async fn rv_composite(backdrop: Value, source: Value) -> Value {
    Value(rustv::rv_composite(backdrop.0, source.0))
}
pub async fn rv_rotate(value: Value, degrees: f64) -> Value {
    Value(rustv::rv_rotate(value.0, degrees))
}
pub async fn rv_complement(value: Value) -> Value {
    Value(rustv::rv_complement(value.0))
}
pub async fn rv_grayscale(value: Value) -> Value {
    Value(rustv::rv_grayscale(value.0))
}
pub async fn rv_lighten(value: Value, amount: f64) -> Value {
    Value(rustv::rv_lighten(value.0, amount))
}
pub async fn rv_darken(value: Value, amount: f64) -> Value {
    Value(rustv::rv_darken(value.0, amount))
}
pub async fn rv_saturate(value: Value, amount: f64) -> Value {
    Value(rustv::rv_saturate(value.0, amount))
}
pub async fn rv_desaturate(value: Value, amount: f64) -> Value {
    Value(rustv::rv_desaturate(value.0, amount))
}

pub async fn rv_simulate(value: Value, kind: String) -> Result<Value, String> {
    rustv::rv_simulate(value.0, kind).map(Value)
}

pub async fn rv_distance(first: Value, second: Value, metric: String) -> Result<f64, String> {
    rustv::rv_distance(first.0, second.0, metric)
}

#[derive(Clone)]
pub struct Named {
    pub p_name: String,
    pub p_value: Value,
}

fn names(items: rustv::RvList<rustv::rv_Named>) -> RvList<Named> {
    RvList::new(
        items
            .into_vec()
            .into_iter()
            .map(|item| Named {
                p_name: item.p_name,
                p_value: Value(item.p_value),
            })
            .collect(),
    )
}

pub async fn rv_named() -> RvList<Named> {
    names(rustv::rv_named())
}

pub async fn rv_nearest(value: Value, limit: u64) -> RvList<Named> {
    names(rustv::rv_nearest(value.0, limit))
}

pub async fn rv_mix(
    first: Value,
    second: Value,
    amount: f64,
    space: String,
) -> Result<Value, String> {
    rustv::rv_mix(first.0, second.0, amount, space).map(Value)
}

pub type Gradient = rustv::rv_Gradient;

pub async fn rv_gradient(colors: RvList<Value>, space: String) -> Result<Gradient, String> {
    let values = colors.elements().map(|v| v.0).collect();
    rustv::rv_gradient(rustv::RvList::new(values), space)
}

pub async fn rv_sample(gradient: Gradient, position: f64) -> Result<Value, String> {
    rustv::rv_sample(gradient, position).map(Value)
}

pub async fn rv_ansi_index(value: Value) -> u64 {
    rustv::rv_ansi_index(value.0)
}

pub async fn rv_ansi(value: Value, truecolor: bool) -> String {
    rustv::rv_ansi(value.0, truecolor)
}

pub async fn rv_paint(
    text: String,
    fg: Option<Value>,
    bg: Option<Value>,
    mode: String,
    bold: bool,
    italic: bool,
    underline: bool,
) -> Result<String, String> {
    rustv::rv_paint(
        text,
        fg.map(|v| v.0),
        bg.map(|v| v.0),
        mode,
        bold,
        italic,
        underline,
    )
}

mod host {
    #[cfg(not(target_family = "wasm"))]
    pub(super) fn rv_entropy() -> Result<u64, String> {
        let mut seed = [0; 8];
        aws_lc_rs::rand::fill(&mut seed).map_err(|_| "random source unavailable")?;
        Ok(u64::from_le_bytes(seed))
    }

    #[cfg(target_family = "wasm")]
    pub(super) fn rv_entropy() -> Result<u64, String> {
        Err("random colors require the native SDK".into())
    }
}

#[cfg(not(target_family = "wasm"))]
pub async fn rv_random(strategy: String) -> Result<Value, String> {
    rustv::rv_random(strategy).map(Value)
}

#[derive(Clone)]
pub struct Iteration {
    pub p_index: u64,
    pub p_temperature: f64,
    pub p_mean: f64,
    pub p_minimum: f64,
    pub p_first: u64,
    pub p_second: u64,
    pub p_colors: RvList<Value>,
}

#[derive(Clone)]
pub struct Palette {
    pub p_colors: RvList<Value>,
    pub p_minimum: f64,
    pub p_history: RvList<Iteration>,
}

#[cfg(not(target_family = "wasm"))]
fn swatches(values: rustv::RvList<rustv::rv_Value>) -> RvList<Value> {
    RvList::new(values.into_vec().into_iter().map(Value).collect())
}

/// Keep the CPU-intensive palette search off the async executor.
#[cfg(not(target_family = "wasm"))]
pub fn rv_distinct(
    count: u64,
    metric: String,
    fixed: RvList<Value>,
    history: bool,
) -> rustv_std::prelude::TaskFuture<Result<Palette, String>> {
    Box::pin(rustv_std::worker(move || {
        let fixed = rustv::RvList::new(fixed.elements().map(|v| v.0).collect());
        let palette = rustv::rv_distinct(count, metric, fixed, history)?;
        let steps = palette
            .p_history
            .into_vec()
            .into_iter()
            .map(|step| Iteration {
                p_index: step.p_index,
                p_temperature: step.p_temperature,
                p_mean: step.p_mean,
                p_minimum: step.p_minimum,
                p_first: step.p_first,
                p_second: step.p_second,
                p_colors: swatches(step.p_colors),
            });
        Ok(Palette {
            p_colors: swatches(palette.p_colors),
            p_minimum: palette.p_minimum,
            p_history: RvList::new(steps.collect()),
        })
    }))
}
