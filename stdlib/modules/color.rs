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

#[cfg(not(target_family = "wasm"))]
fn swatch(color: pastel::Color) -> Value {
    let c = color.to_hsla();
    Value(rustv::rv_Value(c.h, c.s, c.l, c.alpha))
}

#[cfg(not(target_family = "wasm"))]
pub async fn rv_random(strategy: String) -> Result<Value, String> {
    use pastel::random::{strategies, RandomizationStrategy};
    match strategy.as_str() {
        "vivid" => Ok(strategies::Vivid.generate()),
        "rgb" => Ok(strategies::UniformRGB.generate()),
        "gray" => Ok(strategies::UniformGray.generate()),
        "lch_hue" => Ok(strategies::UniformHueLCh.generate()),
        _ => Err(format!("unknown random color strategy: {strategy}")),
    }
    .map(swatch)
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

/// Optimize perceptual separation off the async executor. When every color
/// is fixed there is no optimization score, so measure the fixed set itself.
#[cfg(not(target_family = "wasm"))]
pub fn rv_distinct(
    count: u64,
    metric: String,
    fixed: RvList<Value>,
    history: bool,
) -> rustv_std::prelude::TaskFuture<Result<Palette, String>> {
    use pastel::distinct::{self, DistanceMetric};
    Box::pin(rustv_std::worker(move || {
        if !(2..=256).contains(&count) || fixed.len() > count as usize {
            return Err("expected 2 to 256 colors and at most that many fixed colors".into());
        }
        let metric = match metric.to_ascii_uppercase().as_str() {
            "CIE76" => DistanceMetric::CIE76,
            "CIEDE2000" => DistanceMetric::CIEDE2000,
            _ => return Err(format!("unknown distance metric: {metric}")),
        };
        let mut steps = Vec::new();
        let mut colors: Vec<_> = fixed
            .elements()
            .map(|Value(v)| pastel::Color::from_hsla(v.p_h, v.p_s, v.p_l, v.p_a))
            .collect();
        let minimum = if colors.len() == count as usize {
            let mut minimum = f64::INFINITY;
            for (i, value) in colors.iter().enumerate() {
                for other in &colors[..i] {
                    let d = match metric {
                        DistanceMetric::CIE76 => value.distance_delta_e_cie76(other),
                        DistanceMetric::CIEDE2000 => value.distance_delta_e_ciede2000(other),
                    };
                    minimum = minimum.min(d);
                }
            }
            minimum
        } else {
            let (values, result) =
                distinct::distinct_colors(count as usize, metric, colors, &mut |step| {
                    if history {
                        let distances = step.distance_result;
                        steps.push(Iteration {
                            p_index: step.iteration as u64,
                            p_temperature: step.temperature,
                            p_mean: distances.mean_closest_distance,
                            p_minimum: distances.min_closest_distance,
                            p_first: distances.closest_pair.0 as u64,
                            p_second: distances.closest_pair.1 as u64,
                            p_colors: RvList::new(
                                step.colors.iter().cloned().map(swatch).collect(),
                            ),
                        });
                    }
                });
            colors = values;
            result.min_closest_distance
        };
        distinct::rearrange_sequence(&mut colors, metric);
        Ok(Palette {
            p_colors: RvList::new(colors.into_iter().map(swatch).collect()),
            p_minimum: minimum,
            p_history: RvList::new(steps),
        })
    }))
}
