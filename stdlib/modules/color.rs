// SPDX-License-Identifier: GPL-3.0-only
//! Colors for terminal output, textures and Lantern frames. Keep the source
//! color until conversion to a specific display format is requested.
use super::RvList;
use pastel::{
    ansi::{AnsiColor, Brush, Mode, Style},
    named::NAMED_COLORS,
    Format,
};

pub use pastel::Color as Value;

include!(concat!(env!("RUSTV_CORE_DIR"), "/color.rs"));

// Preserve the original HSL and alpha coordinates across calls to
// operations which still share the parser's native value.
fn coordinates(value: Value) -> rustv::rv_Value {
    let c = value.to_hsla();
    rustv::rv_Value(c.h, c.s, c.l, c.alpha)
}

fn color(value: rustv::rv_Value) -> Value {
    Value::from_hsla(value.p_h, value.p_s, value.p_l, value.p_a)
}

pub async fn rv_parse(text: String) -> Result<Value, String> {
    text.parse().map_err(|_| format!("invalid color: {text}"))
}

pub async fn rv_rgb(red: u64, green: u64, blue: u64) -> Value {
    color(rustv::rv_rgb(red, green, blue))
}

pub async fn rv_gray(lightness: f64) -> Value {
    color(rustv::rv_gray(lightness))
}

pub async fn rv_from_rgb(rgb: u64) -> Value {
    color(rustv::rv_from_rgb(rgb))
}

pub async fn rv_from_rgba(rgba: u64) -> Value {
    color(rustv::rv_from_rgba(rgba))
}

pub async fn rv_packed(value: Value) -> u64 {
    rustv::rv_packed(coordinates(value))
}

pub async fn rv_packed_rgba(value: Value) -> u64 {
    rustv::rv_packed_rgba(coordinates(value))
}

pub type Components = rustv::rv_Components;

pub async fn rv_components(value: Value, space: String) -> Result<Components, String> {
    rustv::rv_components(coordinates(value), space)
}

pub async fn rv_make(space: String, x: f64, y: f64, z: f64, alpha: f64) -> Result<Value, String> {
    rustv::rv_make(space, x, y, z, alpha).map(color)
}

pub async fn rv_hex(value: Value) -> String {
    rustv::rv_hex(coordinates(value))
}

pub async fn rv_format(value: Value, space: String, compact: bool) -> Result<String, String> {
    let style = if compact {
        Format::NoSpaces
    } else {
        Format::Spaces
    };
    Ok(match space.to_ascii_lowercase().as_str() {
        "hex" => value.to_rgb_hex_string(!compact),
        "rgb" => value.to_rgb_string(style),
        "rgb-float" => value.to_rgb_float_string(style),
        "hsl" => value.to_hsl_string(style),
        "hsv" => value.to_hsv_string(style),
        "lab" => value.to_lab_string(style),
        "lch" => value.to_lch_string(style),
        "oklab" => value.to_oklab_string(style),
        "oklch" => value.to_oklch_string(style),
        "cmyk" => value.to_cmyk_string(style),
        _ => return Err(format!("unknown color format: {space}")),
    })
}

pub async fn rv_luminance(value: Value) -> f64 {
    rustv::rv_luminance(coordinates(value))
}
pub async fn rv_brightness(value: Value) -> f64 {
    rustv::rv_brightness(coordinates(value))
}
pub async fn rv_contrast(first: Value, second: Value) -> f64 {
    rustv::rv_contrast(coordinates(first), coordinates(second))
}
pub async fn rv_text_color(background: Value) -> Value {
    color(rustv::rv_text_color(coordinates(background)))
}
pub async fn rv_composite(backdrop: Value, source: Value) -> Value {
    color(rustv::rv_composite(
        coordinates(backdrop),
        coordinates(source),
    ))
}
pub async fn rv_rotate(value: Value, degrees: f64) -> Value {
    color(rustv::rv_rotate(coordinates(value), degrees))
}
pub async fn rv_complement(value: Value) -> Value {
    color(rustv::rv_complement(coordinates(value)))
}
pub async fn rv_grayscale(value: Value) -> Value {
    color(rustv::rv_grayscale(coordinates(value)))
}
pub async fn rv_lighten(value: Value, amount: f64) -> Value {
    color(rustv::rv_lighten(coordinates(value), amount))
}
pub async fn rv_darken(value: Value, amount: f64) -> Value {
    color(rustv::rv_darken(coordinates(value), amount))
}
pub async fn rv_saturate(value: Value, amount: f64) -> Value {
    color(rustv::rv_saturate(coordinates(value), amount))
}
pub async fn rv_desaturate(value: Value, amount: f64) -> Value {
    color(rustv::rv_desaturate(coordinates(value), amount))
}

pub async fn rv_simulate(value: Value, kind: String) -> Result<Value, String> {
    rustv::rv_simulate(coordinates(value), kind).map(color)
}

pub async fn rv_distance(first: Value, second: Value, metric: String) -> Result<f64, String> {
    match metric.to_ascii_uppercase().as_str() {
        "CIE76" => Ok(first.distance_delta_e_cie76(&second)),
        "CIEDE2000" => Ok(first.distance_delta_e_ciede2000(&second)),
        _ => Err(format!("unknown distance metric: {metric}")),
    }
}

#[derive(Clone)]
pub struct Named {
    pub p_name: String,
    pub p_value: Value,
}

pub async fn rv_named() -> RvList<Named> {
    RvList::new(
        NAMED_COLORS
            .iter()
            .map(|item| Named {
                p_name: item.name.into(),
                p_value: item.color.clone(),
            })
            .collect(),
    )
}

pub async fn rv_nearest(value: Value, limit: u64) -> RvList<Named> {
    let mut choices: Vec<_> = NAMED_COLORS.iter().collect();
    choices
        .sort_by_cached_key(|item| (1000.0 * item.color.distance_delta_e_ciede2000(&value)) as u64);
    choices.dedup_by(|a, b| a.color == b.color);
    RvList::new(
        choices
            .into_iter()
            .take(limit.min(NAMED_COLORS.len() as u64) as usize)
            .map(|item| Named {
                p_name: item.name.into(),
                p_value: item.color.clone(),
            })
            .collect(),
    )
}

pub async fn rv_mix(
    first: Value,
    second: Value,
    amount: f64,
    space: String,
) -> Result<Value, String> {
    rustv::rv_mix(coordinates(first), coordinates(second), amount, space).map(color)
}

pub type Gradient = rustv::rv_Gradient;

pub async fn rv_gradient(colors: RvList<Value>, space: String) -> Result<Gradient, String> {
    let values = colors.elements().map(coordinates).collect();
    rustv::rv_gradient(rustv::RvList::new(values), space)
}

pub async fn rv_sample(gradient: Gradient, position: f64) -> Result<Value, String> {
    rustv::rv_sample(gradient, position).map(color)
}

pub async fn rv_ansi_index(value: Value) -> u64 {
    u64::from(value.to_ansi_8bit())
}
pub async fn rv_ansi(value: Value, truecolor: bool) -> String {
    value.to_ansi_sequence(if truecolor {
        Mode::TrueColor
    } else {
        Mode::Ansi8Bit
    })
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
    let mode = Mode::from_mode_str(&mode).map_err(|_| format!("unknown color mode: {mode}"))?;
    let mut style = Style::default();
    if let Some(c) = fg {
        style.foreground(&c);
    }
    if let Some(c) = bg {
        style.on(c);
    }
    style.bold(bold).italic(italic).underline(underline);
    Ok(Brush::from_mode(mode).paint(text, style))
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
        let mut colors: Vec<_> = fixed.elements().collect();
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
                            p_colors: RvList::new(step.colors.clone()),
                        });
                    }
                });
            colors = values;
            result.min_closest_distance
        };
        distinct::rearrange_sequence(&mut colors, metric);
        Ok(Palette {
            p_colors: RvList::new(colors),
            p_minimum: minimum,
            p_history: RvList::new(steps),
        })
    }))
}
