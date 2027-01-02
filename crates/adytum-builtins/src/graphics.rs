//! Minimal self-authored plotting stack (A-61): figure/axes state and
//! self-contained SVG/PNG rendering with no third-party graphics crate.
//!
//! Supported builtins: `figure`, `gcf`, `clf`, `clf`-style reset, `plot`,
//! `scatter`, `bar`, `hist`, `subplot`, `hold`, `grid`, `title`, `xlabel`,
//! `ylabel`, `legend`, `axis`, `xlim`, `ylim`, `saveas` / `print`.
//!
//! A figure holds one or more axes (for `subplot(m,n,k)`); each axes carries
//! its own lines, scatter points, bars, labels, grid, legend and optional
//! axis limits.

use std::io::Write;
use std::sync::{Mutex, OnceLock};

use adytum_core::{AdytumError, Value, rt_error};

type R = Result<Value, AdytumError>;

const PALETTE: &[&str] = &[
    "#1f77b4", "#d62728", "#2ca02c", "#ff7f0e", "#9467bd", "#8c564b",
];
const CMAP_LEVELS: usize = 64;

fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

fn lerp_rgb(a: [u8; 3], b: [u8; 3], t: f64) -> [u8; 3] {
    let t = clamp01(t);
    [
        (a[0] as f64 + (b[0] as f64 - a[0] as f64) * t).round() as u8,
        (a[1] as f64 + (b[1] as f64 - a[1] as f64) * t).round() as u8,
        (a[2] as f64 + (b[2] as f64 - a[2] as f64) * t).round() as u8,
    ]
}

/// Self-authored colour map: 64-entry RGB lookup table.
#[derive(Clone)]
struct Cmap {
    lut: [[u8; 3]; CMAP_LEVELS],
    raw: Option<Vec<[f64; 3]>>,
}

impl Cmap {
    fn by_name(name: &str) -> Option<Self> {
        let lower = name.to_ascii_lowercase();
        let mut lut = [[0u8; 3]; CMAP_LEVELS];
        match lower.as_str() {
            "adytum" | "parula" => {
                let stops: [(f64, [u8; 3]); 5] = [
                    (0.0, [0x1f, 0x3b, 0x8c]),
                    (0.25, [0x1f, 0x9b, 0xd1]),
                    (0.5, [0x3f, 0xbf, 0x7f]),
                    (0.75, [0xf2, 0xd1, 0x3a]),
                    (1.0, [0xc9, 0x2a, 0x2a]),
                ];
                for (i, slot) in lut.iter_mut().enumerate() {
                    let t = i as f64 / (CMAP_LEVELS - 1) as f64;
                    let mut seg = 0usize;
                    while seg + 2 < stops.len() && t > stops[seg + 1].0 {
                        seg += 1;
                    }
                    let (t0, c0) = stops[seg];
                    let (t1, c1) = stops[seg + 1];
                    *slot = lerp_rgb(c0, c1, (t - t0) / (t1 - t0));
                }
            }
            "gray" | "grey" => {
                for (i, slot) in lut.iter_mut().enumerate() {
                    let v = (i as f64 / (CMAP_LEVELS - 1) as f64 * 255.0).round() as u8;
                    *slot = [v, v, v];
                }
            }
            "hot" => {
                for (i, slot) in lut.iter_mut().enumerate() {
                    let t = i as f64 / (CMAP_LEVELS - 1) as f64;
                    let (r, g, b) = if t < 0.375 {
                        (t / 0.375, 0.0, 0.0)
                    } else if t < 0.75 {
                        (1.0, (t - 0.375) / 0.375, 0.0)
                    } else {
                        (1.0, 1.0, (t - 0.75) / 0.25)
                    };
                    *slot = [
                        (clamp01(r) * 255.0).round() as u8,
                        (clamp01(g) * 255.0).round() as u8,
                        (clamp01(b) * 255.0).round() as u8,
                    ];
                }
            }
            "jet" => {
                for (i, slot) in lut.iter_mut().enumerate() {
                    let t = i as f64 / (CMAP_LEVELS - 1) as f64;
                    let r = clamp01(1.5 - (4.0 * t - 3.0).abs());
                    let g = clamp01(1.5 - (4.0 * t - 2.0).abs());
                    let b = clamp01(1.5 - (4.0 * t - 1.0).abs());
                    *slot = [
                        (r * 255.0).round() as u8,
                        (g * 255.0).round() as u8,
                        (b * 255.0).round() as u8,
                    ];
                }
            }
            "cool" => {
                for (i, slot) in lut.iter_mut().enumerate() {
                    let t = i as f64 / (CMAP_LEVELS - 1) as f64;
                    *slot = [
                        (t * 255.0).round() as u8,
                        ((1.0 - t) * 255.0).round() as u8,
                        255,
                    ];
                }
            }
            _ => return None,
        }
        Some(Cmap { lut, raw: None })
    }

    fn from_matrix(rows: &[[f64; 3]]) -> Option<Self> {
        if rows.is_empty() {
            return None;
        }
        let mut lut = [[0u8; 3]; CMAP_LEVELS];
        for (i, slot) in lut.iter_mut().enumerate() {
            let t = i as f64 / (CMAP_LEVELS - 1) as f64;
            let pos = t * (rows.len() - 1) as f64;
            let lo = pos.floor() as usize;
            let hi = (lo + 1).min(rows.len() - 1);
            let frac = pos - lo as f64;
            let mut rgb = [0u8; 3];
            for k in 0..3 {
                let v = rows[lo][k] * (1.0 - frac) + rows[hi][k] * frac;
                rgb[k] = (clamp01(v) * 255.0).round() as u8;
            }
            *slot = rgb;
        }
        Some(Cmap {
            lut,
            raw: Some(rows.to_vec()),
        })
    }

    fn to_value(&self) -> Value {
        let rows: Vec<[f64; 3]> = if let Some(raw) = &self.raw {
            raw.clone()
        } else {
            self.lut
                .iter()
                .map(|c| {
                    [
                        c[0] as f64 / 255.0,
                        c[1] as f64 / 255.0,
                        c[2] as f64 / 255.0,
                    ]
                })
                .collect()
        };
        let n = rows.len();
        let mut data = Vec::with_capacity(n * 3);
        for c in 0..3 {
            for row in &rows {
                data.push(row[c]);
            }
        }
        Value::Double(adytum_core::NumericArray::from_column_major(
            adytum_core::Dims::matrix(n, 3),
            data,
        ))
    }
}

impl Default for Cmap {
    fn default() -> Self {
        Cmap::by_name("adytum").unwrap_or(Cmap {
            lut: [[0u8; 3]; CMAP_LEVELS],
            raw: None,
        })
    }
}

/// A heatmap image attached to axes (`imagesc`/`pcolor`).
#[derive(Clone)]
struct Heatmap {
    /// Row-major element values (`rows * cols`).
    z: Vec<f64>,
    rows: usize,
    cols: usize,
    x_range: (f64, f64),
    y_range: (f64, f64),
}

impl Heatmap {
    /// Colour limits: explicit `clim` or the finite data range (equal values
    /// expand to `v ± 1`).
    fn clim_range(&self, clim: Option<(f64, f64)>) -> (f64, f64) {
        if let Some(c) = clim {
            return c;
        }
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for &v in &self.z {
            if v.is_finite() {
                lo = lo.min(v);
                hi = hi.max(v);
            }
        }
        if !lo.is_finite() || !hi.is_finite() {
            return (0.0, 1.0);
        }
        if (hi - lo).abs() < f64::EPSILON {
            return (lo - 1.0, hi + 1.0);
        }
        (lo, hi)
    }

    /// LUT index for a value (None for NaN/missing cells).
    fn color_index(&self, v: f64, clim: Option<(f64, f64)>) -> Option<usize> {
        if !v.is_finite() {
            return None;
        }
        let (lo, hi) = self.clim_range(clim);
        let t = if hi > lo {
            ((v - lo) / (hi - lo)).clamp(0.0, 1.0)
        } else {
            0.5
        };
        Some(((t * (CMAP_LEVELS - 1) as f64).round() as usize).min(CMAP_LEVELS - 1))
    }
}

const WIDTH: usize = 640;
const HEIGHT: usize = 480;

/// Self-authored 5x7 ASCII dot-matrix font (95 glyphs, 0x20..=0x7E), each in an 8x8 cell.
pub(crate) const FONT8X8: [[u8; 8]; 95] = [
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], // space
    [0x20, 0x20, 0x20, 0x20, 0x20, 0x00, 0x20, 0x00], // !
    [0x50, 0x50, 0x50, 0x00, 0x00, 0x00, 0x00, 0x00], // "
    [0x50, 0x50, 0xF8, 0x50, 0xF8, 0x50, 0x50, 0x00], // #
    [0x70, 0xA0, 0x70, 0x28, 0x70, 0xA0, 0x70, 0x00], // $
    [0xC8, 0xD0, 0x10, 0x20, 0x40, 0x58, 0x98, 0x00], // %
    [0x60, 0x90, 0xA0, 0x40, 0xA8, 0x90, 0x68, 0x00], // &
    [0x20, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], // '
    [0x10, 0x20, 0x40, 0x40, 0x40, 0x20, 0x10, 0x00], // (
    [0x40, 0x20, 0x10, 0x10, 0x10, 0x20, 0x40, 0x00], // )
    [0x00, 0x20, 0xF8, 0xF8, 0x20, 0x00, 0x00, 0x00], // *
    [0x00, 0x20, 0x20, 0xF8, 0x20, 0x20, 0x00, 0x00], // +
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x20, 0x40, 0x00], // ,
    [0x00, 0x00, 0x00, 0xF8, 0x00, 0x00, 0x00, 0x00], // -
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x20, 0x00], // .
    [0x08, 0x10, 0x10, 0x20, 0x40, 0x40, 0x80, 0x00], // /
    [0x70, 0x88, 0x88, 0x88, 0x88, 0x88, 0x70, 0x00], // 0
    [0x20, 0x60, 0x20, 0x20, 0x20, 0x20, 0x70, 0x00], // 1
    [0x70, 0x88, 0x08, 0x10, 0x20, 0x40, 0xF8, 0x00], // 2
    [0x70, 0x88, 0x18, 0x20, 0x18, 0x88, 0x70, 0x00], // 3
    [0x10, 0x30, 0x30, 0x50, 0xF8, 0x10, 0x10, 0x00], // 4
    [0xF8, 0x80, 0x80, 0xF0, 0x08, 0x08, 0xF0, 0x00], // 5
    [0x70, 0x80, 0x80, 0xF0, 0x88, 0x88, 0x70, 0x00], // 6
    [0xF8, 0x08, 0x10, 0x10, 0x10, 0x20, 0x20, 0x00], // 7
    [0x70, 0x88, 0x88, 0x70, 0x88, 0x88, 0x70, 0x00], // 8
    [0x70, 0x88, 0x88, 0x78, 0x08, 0x08, 0x70, 0x00], // 9
    [0x00, 0x00, 0x20, 0x00, 0x00, 0x20, 0x00, 0x00], // :
    [0x00, 0x00, 0x20, 0x00, 0x00, 0x20, 0x40, 0x00], // ;
    [0x00, 0x08, 0x70, 0x80, 0x70, 0x08, 0x00, 0x00], // <
    [0x00, 0x00, 0xF8, 0x00, 0xF8, 0x00, 0x00, 0x00], // =
    [0x00, 0x80, 0x70, 0x08, 0x70, 0x80, 0x00, 0x00], // >
    [0x70, 0x88, 0x18, 0x20, 0x20, 0x00, 0x20, 0x00], // ?
    [0x70, 0x88, 0xB8, 0xA8, 0x78, 0x00, 0x00, 0x00], // @
    [0x20, 0x20, 0x50, 0x50, 0x70, 0x88, 0x88, 0x00], // A
    [0xF0, 0x88, 0x88, 0xF0, 0x88, 0x88, 0xF0, 0x00], // B
    [0x70, 0x88, 0x80, 0x80, 0x80, 0x88, 0x70, 0x00], // C
    [0xE0, 0x90, 0x88, 0x88, 0x88, 0x90, 0xE0, 0x00], // D
    [0xF8, 0x80, 0x80, 0xF0, 0x80, 0x80, 0xF8, 0x00], // E
    [0xF8, 0x80, 0x80, 0xF0, 0x80, 0x80, 0x80, 0x00], // F
    [0x70, 0x88, 0x80, 0xB8, 0x88, 0x88, 0x70, 0x00], // G
    [0x88, 0x88, 0x88, 0xF8, 0x88, 0x88, 0x88, 0x00], // H
    [0x70, 0x20, 0x20, 0x20, 0x20, 0x20, 0x70, 0x00], // I
    [0x08, 0x08, 0x08, 0x08, 0x08, 0x88, 0x70, 0x00], // J
    [0x88, 0x90, 0xA0, 0xC0, 0xA0, 0x90, 0x88, 0x00], // K
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0xF8, 0x00], // L
    [0x88, 0xD8, 0xD8, 0xA8, 0x88, 0x88, 0x88, 0x00], // M
    [0x88, 0xC8, 0xC8, 0xA8, 0x98, 0x98, 0x88, 0x00], // N
    [0x70, 0x88, 0x88, 0x88, 0x88, 0x88, 0x70, 0x00], // O
    [0xF0, 0x88, 0x88, 0xF0, 0x80, 0x80, 0x80, 0x00], // P
    [0x70, 0x88, 0x88, 0x88, 0xA8, 0x98, 0x78, 0x00], // Q
    [0xF0, 0x88, 0x88, 0xF0, 0x90, 0x90, 0x88, 0x00], // R
    [0x70, 0x88, 0x80, 0x70, 0x08, 0x88, 0x70, 0x00], // S
    [0xF8, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x00], // T
    [0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x70, 0x00], // U
    [0x88, 0x88, 0x50, 0x50, 0x50, 0x20, 0x20, 0x00], // V
    [0x88, 0x88, 0x88, 0xA8, 0x70, 0x50, 0x50, 0x00], // W
    [0x88, 0x50, 0x50, 0x20, 0x50, 0x50, 0x88, 0x00], // X
    [0x88, 0x50, 0x50, 0x20, 0x20, 0x20, 0x20, 0x00], // Y
    [0xF8, 0x10, 0x10, 0x20, 0x40, 0x40, 0xF8, 0x00], // Z
    [0x70, 0x40, 0x40, 0x40, 0x40, 0x40, 0x70, 0x00], // [
    [0x80, 0x40, 0x40, 0x20, 0x10, 0x10, 0x08, 0x00], // \
    [0x70, 0x10, 0x10, 0x10, 0x10, 0x10, 0x70, 0x00], // ]
    [0x20, 0x50, 0x88, 0x00, 0x00, 0x00, 0x00, 0x00], // ^
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF8, 0x00], // _
    [0x40, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], // `
    [0x00, 0x00, 0x30, 0x48, 0x38, 0x28, 0x18, 0x00], // a
    [0x80, 0x80, 0x80, 0xF0, 0x88, 0x88, 0xF0, 0x00], // b
    [0x00, 0x00, 0x70, 0x88, 0x80, 0x88, 0x70, 0x00], // c
    [0x08, 0x08, 0x08, 0x78, 0x88, 0x88, 0x78, 0x00], // d
    [0x00, 0x00, 0x70, 0x88, 0xF8, 0x88, 0x70, 0x00], // e
    [0x30, 0x40, 0x40, 0xF0, 0x40, 0x40, 0x40, 0x00], // f
    [0x00, 0x00, 0x78, 0x88, 0x88, 0x88, 0x78, 0x00], // g
    [0x80, 0x80, 0x80, 0xF0, 0x88, 0x88, 0x88, 0x00], // h
    [0x00, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x00], // i
    [0x00, 0x20, 0x20, 0x20, 0x20, 0x20, 0x40, 0x00], // j
    [0x80, 0x80, 0x98, 0xE0, 0xE0, 0x90, 0x88, 0x00], // k
    [0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x00], // l
    [0x00, 0x00, 0xD0, 0xA8, 0xA8, 0xA8, 0xA8, 0x00], // m
    [0x00, 0x00, 0xF0, 0x88, 0x88, 0x88, 0x88, 0x00], // n
    [0x00, 0x00, 0x70, 0x88, 0x88, 0x88, 0x70, 0x00], // o
    [0x00, 0x00, 0xF0, 0x88, 0x88, 0x88, 0xF0, 0x00], // p
    [0x00, 0x00, 0x78, 0x88, 0x88, 0x88, 0x78, 0x00], // q
    [0x00, 0x00, 0xF0, 0x80, 0x80, 0x80, 0x80, 0x00], // r
    [0x00, 0x00, 0x78, 0x80, 0x70, 0x08, 0xF0, 0x00], // s
    [0x20, 0x20, 0xF8, 0x20, 0x20, 0x20, 0x10, 0x00], // t
    [0x00, 0x00, 0x88, 0x88, 0x88, 0x88, 0x70, 0x00], // u
    [0x00, 0x00, 0x88, 0x88, 0x50, 0x20, 0x20, 0x00], // v
    [0x00, 0x00, 0x88, 0x88, 0xA8, 0x70, 0x50, 0x00], // w
    [0x00, 0x00, 0x88, 0x50, 0x20, 0x50, 0x88, 0x00], // x
    [0x00, 0x00, 0x88, 0x50, 0x50, 0x20, 0x40, 0x00], // y
    [0x00, 0x00, 0xF8, 0x10, 0x20, 0x40, 0xF8, 0x00], // z
    [0x10, 0x20, 0x20, 0x40, 0x20, 0x20, 0x10, 0x00], // {
    [0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x00], // |
    [0x40, 0x20, 0x20, 0x10, 0x20, 0x20, 0x40, 0x00], // }
    [0x00, 0x00, 0x40, 0xA8, 0x10, 0x00, 0x00, 0x00], // ~
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LineStyle {
    Solid,
    Dashed,
    Dotted,
    DashDot,
}

impl LineStyle {
    fn dash_pattern(self) -> Option<&'static [f64]> {
        match self {
            LineStyle::Solid => None,
            LineStyle::Dashed => Some(&[8.0, 4.0]),
            LineStyle::Dotted => Some(&[2.0, 3.0]),
            LineStyle::DashDot => Some(&[8.0, 3.0, 2.0, 3.0]),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Marker {
    None,
    Circle,
    Square,
    Diamond,
    Plus,
}

fn marker_from_char(ch: char) -> Option<Marker> {
    Some(match ch {
        'o' | '.' => Marker::Circle,
        's' => Marker::Square,
        'd' | '^' | 'v' | '>' | '<' => Marker::Diamond,
        '+' | '*' | 'p' | 'h' | 'x' => Marker::Plus,
        _ => return None,
    })
}

fn marker_from_name(name: &str) -> Option<Marker> {
    let n = name.trim();
    if n.is_empty() || n.eq_ignore_ascii_case("none") {
        return Some(Marker::None);
    }
    let mut chars = n.chars();
    let ch = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    marker_from_char(ch)
}

fn color_from_char(ch: char) -> Option<[u8; 3]> {
    Some(match ch {
        'r' => [255, 0, 0],
        'g' => [0, 160, 0],
        'b' => [0, 0, 255],
        'c' => [0, 200, 220],
        'm' => [200, 0, 200],
        'y' => [220, 200, 0],
        'k' => [0, 0, 0],
        'w' => [255, 255, 255],
        _ => return None,
    })
}

fn parse_hex_color(s: &str) -> Option<[u8; 3]> {
    if s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        let r = u8::from_str_radix(&s[1..3], 16).ok()?;
        let g = u8::from_str_radix(&s[3..5], 16).ok()?;
        let b = u8::from_str_radix(&s[5..7], 16).ok()?;
        Some([r, g, b])
    } else {
        None
    }
}

type PlotFormat = (Option<[u8; 3]>, Option<LineStyle>, Option<Marker>);

/// Parses a format string such as `'r--'`, `'b-o'` or `'#ff8800:'`.
fn parse_plot_format(spec: &str) -> Option<PlotFormat> {
    if spec.is_empty() {
        return None;
    }
    let chars: Vec<char> = spec.chars().collect();
    let mut color = None;
    let mut style = None;
    let mut marker = None;
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '#' {
            if i + 7 > chars.len() {
                return None;
            }
            let hex: String = chars[i..i + 7].iter().collect();
            color = Some(parse_hex_color(&hex)?);
            i += 7;
            continue;
        }
        if let Some(c) = color_from_char(ch) {
            color = Some(c);
            i += 1;
            continue;
        }
        match ch {
            '-' => {
                if chars.get(i + 1) == Some(&'-') {
                    style = Some(LineStyle::Dashed);
                    i += 2;
                } else if chars.get(i + 1) == Some(&'.') {
                    style = Some(LineStyle::DashDot);
                    i += 2;
                } else {
                    style = Some(LineStyle::Solid);
                    i += 1;
                }
            }
            ':' => {
                style = Some(LineStyle::Dotted);
                i += 1;
            }
            other => {
                marker = Some(marker_from_char(other)?);
                i += 1;
            }
        }
    }
    Some((color, style, marker))
}

fn rgb_hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn palette_rgb(i: usize) -> [u8; 3] {
    let (r, g, b) = hex_color(PALETTE[i % PALETTE.len()]);
    [r, g, b]
}

/// Free text drawn at data coordinates (`text(x, y, str)`).
#[derive(Clone)]
struct TextItem {
    x: f64,
    y: f64,
    text: String,
    size: f64,
    color: [u8; 3],
}

/// Rectangle/ellipse shape in data coordinates (`rectangle`).
#[derive(Clone)]
struct RectShape {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    curvature: [f64; 2],
    face: Option<[u8; 3]>,
    edge: Option<[u8; 3]>,
}

/// Arbitrary filled polygon in data coordinates (`fill`/`patch`).
#[derive(Clone)]
struct PolyShape {
    xs: Vec<f64>,
    ys: Vec<f64>,
    face: Option<[u8; 3]>,
    edge: Option<[u8; 3]>,
}

/// Figure-coordinate annotation (0..1 relative to the canvas).
#[derive(Clone)]
enum Annotation {
    Textbox {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        text: String,
        size: f64,
        color: [u8; 3],
    },
    TextArrow {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        text: String,
        size: f64,
        color: [u8; 3],
    },
}

/// Exact RGB triplet from a numeric [r g b] value in [0,1].
fn color_exact_of(v: &Value) -> Option<[f64; 3]> {
    let Value::Double(a) = v else {
        return None;
    };
    let d = a.data();
    if d.len() == 3 && d.iter().all(|x| (0.0..=1.0).contains(x)) {
        Some([d[0], d[1], d[2]])
    } else {
        None
    }
}

/// Parses a colour given as a letter (`'r'`), a full name (`'red'`), a hex
/// string (`'#ff8800'`) or an RGB triplet in [0, 1].
fn parse_colorish(v: &Value) -> Option<[u8; 3]> {
    // A numeric [r g b] in [0,1] is quantized to 8-bit for storage.
    if let Value::Double(a) = v {
        let d = a.data();
        if d.len() == 3 && d.iter().all(|x| (0.0..=1.0).contains(x)) {
            return Some([
                (d[0] * 255.0).round() as u8,
                (d[1] * 255.0).round() as u8,
                (d[2] * 255.0).round() as u8,
            ]);
        }
    }
    if let Value::Char(a) = v {
        let s = a.as_string().to_ascii_lowercase();
        let named = match s.as_str() {
            "white" => Some([255, 255, 255]),
            "black" => Some([0, 0, 0]),
            "red" => Some([255, 0, 0]),
            "green" => Some([0, 160, 0]),
            "blue" => Some([0, 0, 255]),
            "yellow" => Some([220, 200, 0]),
            "cyan" => Some([0, 200, 220]),
            "magenta" => Some([200, 0, 200]),
            _ => None,
        };
        if named.is_some() {
            return named;
        }
    }
    parse_color_value(v)
}

#[derive(Clone)]
struct Line {
    xs: Vec<f64>,
    ys: Vec<f64>,
    /// Palette index used when no explicit colour was given.
    color: usize,
    /// Concrete RGB colour used for drawing.
    color_rgb: [u8; 3],
    style: LineStyle,
    width: f64,
    marker: Marker,
    marker_size: f64,
    tag: String,
    /// Exact RGB triplet from a numeric Color value, if one was given.
    color_exact: Option<[f64; 3]>,
}

impl Line {
    fn new(xs: Vec<f64>, ys: Vec<f64>, color: usize) -> Self {
        Line {
            xs,
            ys,
            color,
            color_rgb: palette_rgb(color),
            style: LineStyle::Solid,
            width: 0.5,
            marker: Marker::None,
            marker_size: 6.0,
            tag: String::new(),
            color_exact: None,
        }
    }
}

#[derive(Clone)]
struct Points {
    xs: Vec<f64>,
    ys: Vec<f64>,
    color_rgb: [u8; 3],
    marker: Marker,
    marker_size: f64,
    /// Per-point sizes from `scatter(x,y,S)`; empty means uniform `marker_size`.
    size_data: Vec<f64>,
}

impl Points {
    fn new(xs: Vec<f64>, ys: Vec<f64>, color: usize) -> Self {
        Points {
            xs,
            ys,
            color_rgb: palette_rgb(color),
            marker: Marker::Circle,
            marker_size: 6.0,
            size_data: Vec::new(),
        }
    }

    fn size_at(&self, idx: usize) -> f64 {
        self.size_data.get(idx).copied().unwrap_or(self.marker_size)
    }

    fn sizes(&self) -> Vec<f64> {
        if self.size_data.is_empty() {
            vec![self.marker_size; self.xs.len()]
        } else {
            self.size_data.clone()
        }
    }
}

#[derive(Clone)]
struct Bars {
    xs: Vec<f64>,
    heights: Vec<f64>,
    color: usize,
    /// Baseline for each bar (used by stacked bars); empty means 0.0.
    bottoms: Vec<f64>,
    /// Explicit bar width; None derives the width from x spacing.
    width: Option<f64>,
}

impl Bars {
    fn bar_width(&self) -> f64 {
        self.width.unwrap_or_else(|| bar_width(&self.xs))
    }

    fn bottom_at(&self, idx: usize) -> f64 {
        self.bottoms.get(idx).copied().unwrap_or(0.0)
    }

    fn top_at(&self, idx: usize) -> f64 {
        self.bottom_at(idx) + self.heights.get(idx).copied().unwrap_or(0.0)
    }
}

#[derive(Clone)]
struct Line3 {
    pts: Vec<(f64, f64, f64)>,
    color: usize,
}

/// Simple axonometric projection for 3D plots: u = x - 0.5z, v = y - 0.4z.
fn project3(x: f64, y: f64, z: f64) -> (f64, f64) {
    (x - 0.5 * z, y - 0.4 * z)
}

#[derive(Clone, Default)]
struct Axes {
    lines: Vec<Line>,
    lines3d: Vec<Line3>,
    points: Vec<Points>,
    bars: Vec<Bars>,
    title: String,
    xlabel: String,
    ylabel: String,
    zlabel: String,
    title_fs: Option<f64>,
    xlabel_fs: Option<f64>,
    ylabel_fs: Option<f64>,
    zlabel_fs: Option<f64>,
    grid: bool,
    legend: Vec<String>,
    xlim: Option<(f64, f64)>,
    ylim: Option<(f64, f64)>,
    heatmap: Option<Heatmap>,
    cmap: Cmap,
    clim: Option<(f64, f64)>,
    show_colorbar: bool,
    texts: Vec<TextItem>,
    shapes: Vec<RectShape>,
    polygons: Vec<PolyShape>,
    zlim: Option<(f64, f64)>,
    xticks: Option<Vec<f64>>,
    yticks: Option<Vec<f64>>,
    font_size: Option<f64>,
    axis_off: bool,
    axis_equal: bool,
    axis_square: bool,
    axis_tight: bool,
    box_on: bool,
    visible_off: bool,
    position: Option<[f64; 4]>,
    xticklabel: Option<Value>,
    yticklabel: Option<Value>,
    xscale: Option<String>,
    yscale: Option<String>,
    tag: String,
    userdata: Option<Value>,
    units: Option<String>,
    nextplot: Option<String>,
    ax_color: Option<[f64; 3]>,
    data_aspect: Option<[f64; 3]>,
}

impl Axes {
    fn clear_series(&mut self) {
        self.lines.clear();
        self.points.clear();
        self.bars.clear();
        self.lines3d.clear();
        self.heatmap = None;
        self.texts.clear();
        self.shapes.clear();
        self.polygons.clear();
    }
}

#[derive(Clone)]
pub(crate) struct Figure {
    axes: Vec<Axes>,
    current: usize,
    hold: bool,
    layout: Option<(usize, usize)>,
    sgtitle: String,
    annotations: Vec<Annotation>,
    next_idx: usize,
    name: String,
    color: [f64; 3],
    position: [f64; 4],
    visible: bool,
    tag: String,
    userdata: Option<Value>,
    number: usize,
}

impl Figure {
    fn new() -> Self {
        Self {
            axes: vec![Axes::default()],
            current: 0,
            hold: false,
            layout: None,
            sgtitle: String::new(),
            annotations: Vec::new(),
            next_idx: 0,
            name: String::new(),
            color: [1.0, 1.0, 1.0],
            position: [0.0, 0.0, 0.8, 0.8],
            visible: true,
            tag: String::new(),
            userdata: None,
            number: 1,
        }
    }

    fn cur_mut(&mut self) -> &mut Axes {
        if self.current >= self.axes.len() {
            self.current = 0;
        }
        &mut self.axes[self.current]
    }
}

#[derive(Default)]
struct State {
    figures: Vec<(usize, Figure)>,
    current: usize,
    deleted_handles: Vec<(String, f64)>,
    /// Numeric figure ids created/returned by `figure`/`gcf`; used by `class()`
    /// so that a plain numeric `1` is not mistaken for a figure handle.
    class_figure_ids: Vec<usize>,
}

fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(State::default()))
}

/// Clears the per-session `class()` figure-handle provenance without touching
/// open figures (used between independent oracle cases).
pub fn reset_class_handles() {
    state().lock().unwrap().class_figure_ids.clear();
}

/// Records a numeric figure id as a `matlab.ui.Figure` handle for `class()`.
fn mark_class_figure(id: usize) {
    let mut st = state().lock().unwrap();
    if !st.class_figure_ids.contains(&id) {
        st.class_figure_ids.push(id);
    }
}

fn current_figure_mut(st: &mut State) -> Option<&mut Figure> {
    let cur = st.current;
    st.figures
        .iter_mut()
        .find(|(i, _)| *i == cur)
        .map(|(_, f)| f)
}

fn text_of(v: &Value) -> String {
    match v {
        Value::Char(a) => a.as_string(),
        Value::String(a) => a.data().first().cloned().unwrap_or_default(),
        _ => adytum_builtins_display(v),
    }
}

fn adytum_builtins_display(v: &Value) -> String {
    crate::display::format_value(v, crate::display::Format::Short)
}

fn real_vec(v: &Value) -> Result<Vec<f64>, AdytumError> {
    match v {
        Value::Double(a) => Ok(a.data().to_vec()),
        Value::Single(a) => Ok(a.data().iter().map(|&x| x as f64).collect()),
        Value::Int(a) => Ok(a.data().iter().map(|&x| x as f64).collect()),
        Value::Logical(a) => Ok(a
            .data()
            .iter()
            .map(|&b| if b { 1.0 } else { 0.0 })
            .collect()),
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            "plot: expected numeric coordinates",
        )),
    }
}

fn first(args: &[Value]) -> Result<&Value, AdytumError> {
    args.first()
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "not enough input arguments"))
}

/// Builtin `figure`: creates or selects a figure and returns its id.
pub fn figure(args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    if st.figures.is_empty() {
        st.figures.push((1, Figure::new()));
        st.current = 1;
    }
    if let Some(arg) = args.first() {
        if let Some(id) = arg.as_f64().filter(|x| x.fract() == 0.0 && *x >= 1.0) {
            let id = id as usize;
            if !st.figures.iter().any(|(i, _)| *i == id) {
                st.figures.push((id, Figure::new()));
            }
            st.current = id;
        }
    }
    // Name-Value pairs ('Name', 'Color', 'Position') on the current figure.
    let pairs = collect_nv("figure", args, 0).unwrap_or_default();
    if let Some(fig) = current_figure_mut(&mut st) {
        for (key, val) in pairs {
            match key.as_str() {
                "name" => fig.name = text_of(&val),
                "visible" => {
                    fig.visible = !text_of(&val).eq_ignore_ascii_case("off");
                }
                "color" => {
                    if let Value::Double(a) = &val {
                        let d = a.data();
                        if d.len() == 3 && d.iter().all(|x| (0.0..=1.0).contains(x)) {
                            fig.color = [d[0], d[1], d[2]];
                            continue;
                        }
                    }
                    let c = parse_colorish(&val).unwrap_or([255, 255, 255]);
                    fig.color = [
                        c[0] as f64 / 255.0,
                        c[1] as f64 / 255.0,
                        c[2] as f64 / 255.0,
                    ];
                }
                "position" => {
                    if let Some(v) = vector_f64(&val) {
                        if v.len() == 4 {
                            fig.position = [v[0], v[1], v[2], v[3]];
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let current = st.current;
    drop(st);
    mark_class_figure(current);
    Ok(Value::scalar(current as f64))
}

/// Builtin `gcf`: returns the current figure id.
pub fn gcf(_args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let current = st.current;
    drop(st);
    mark_class_figure(current);
    Ok(Value::scalar(current as f64))
}

/// Builtin `clf`: clears the current figure.
pub fn clf(_args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    if let Some(f) = current_figure_mut(&mut st) {
        *f = Figure::new();
    }
    Ok(Value::empty_double())
}

fn ensure_figure(st: &mut State) {
    if st.figures.is_empty() {
        st.figures.push((1, Figure::new()));
        st.current = 1;
    }
    for (id, fig) in st.figures.iter_mut() {
        fig.number = *id;
    }
}

/// Builtin `plot`: adds a line (or replaces lines when `hold` is off).
fn plot_prop_name(text: &str) -> Option<&'static str> {
    match text.to_ascii_lowercase().as_str() {
        "linewidth" => Some("LineWidth"),
        "color" => Some("Color"),
        "linestyle" => Some("LineStyle"),
        "marker" => Some("Marker"),
        "markersize" => Some("MarkerSize"),
        "displayname" => Some("DisplayName"),
        _ => None,
    }
}

fn parse_color_value(v: &Value) -> Option<[u8; 3]> {
    match v {
        Value::Char(a) => {
            let s = a.as_string();
            if let Some(c) = parse_hex_color(&s) {
                Some(c)
            } else {
                let mut ch = s.chars();
                let c = ch.next()?;
                if ch.next().is_some() {
                    return None;
                }
                color_from_char(c)
            }
        }
        Value::String(a) => parse_hex_color(&a.data().first().cloned().unwrap_or_default()),
        Value::Double(a) if a.data().len() == 3 => {
            let d = a.data();
            if d.iter().all(|x| (0.0..=1.0).contains(x)) {
                Some([
                    (d[0] * 255.0).round() as u8,
                    (d[1] * 255.0).round() as u8,
                    (d[2] * 255.0).round() as u8,
                ])
            } else {
                None
            }
        }
        _ => None,
    }
}

fn parse_style_value(v: &Value) -> Option<LineStyle> {
    let s = match v {
        Value::Char(a) => a.as_string(),
        Value::String(a) => a.data().first().cloned().unwrap_or_default(),
        _ => return None,
    };
    match s.as_str() {
        "-" => Some(LineStyle::Solid),
        "--" => Some(LineStyle::Dashed),
        ":" => Some(LineStyle::Dotted),
        "-." => Some(LineStyle::DashDot),
        _ => None,
    }
}

/// Builtin `plot`: line plots with format strings and Name-Value styling.
/// Supports `plot(y)`, `plot(x, y)`, multiple series and per-series format
/// strings (`'r--'`, `'b-o'`) plus `LineWidth`, `Color`, `LineStyle`, `Marker`,
/// `MarkerSize`.
/// Parses a plot-style argument list (data series, format strings and
/// Name-Value pairs). Returns each series with whether its colour was set
/// explicitly.
fn parse_plot_series(who: &str, args: &[Value]) -> Result<Vec<(Line, bool)>, AdytumError> {
    if args.is_empty() {
        return Err(rt_error(
            "Adytum:InvalidCall",
            format!("{who}: not enough input arguments"),
        ));
    }
    let is_text = |v: &Value| matches!(v, Value::Char(_) | Value::String(_));
    let text_of_v = |v: &Value| -> String {
        match v {
            Value::Char(a) => a.as_string(),
            Value::String(a) => a.data().first().cloned().unwrap_or_default(),
            _ => String::new(),
        }
    };
    let mut series: Vec<Line> = Vec::new();
    let mut explicit_colors: Vec<bool> = Vec::new();
    let mut pending: Option<Vec<f64>> = None;
    let push_y = |px: Vec<f64>, series: &mut Vec<Line>, explicit_colors: &mut Vec<bool>| {
        let n = px.len();
        let xs: Vec<f64> = (1..=n).map(|k| k as f64).collect();
        series.push(Line::new(xs, px, 0));
        explicit_colors.push(false);
    };
    let mut i = 0usize;
    while i < args.len() {
        let arg = &args[i];
        if is_text(arg) {
            if let Some(px) = pending.take() {
                push_y(px, &mut series, &mut explicit_colors);
            }
            let text = text_of_v(arg);
            if let Some(prop) = plot_prop_name(&text) {
                if i + 1 >= args.len() {
                    return Err(rt_error(
                        "Adytum:InvalidCall",
                        format!("{who}: property '{prop}' requires a value"),
                    ));
                }
                let val = &args[i + 1];
                let Some(last) = series.last_mut() else {
                    return Err(rt_error(
                        "Adytum:InvalidCall",
                        format!("{who}: property '{prop}' given before any data"),
                    ));
                };
                match prop {
                    "LineWidth" => {
                        let w = val.as_f64().ok_or_else(|| {
                            rt_error(
                                "Adytum:InvalidArgument",
                                format!("{who}: LineWidth must be a number"),
                            )
                        })?;
                        if !w.is_finite() || w <= 0.0 {
                            return Err(rt_error(
                                "Adytum:InvalidArgument",
                                format!("{who}: LineWidth must be positive"),
                            ));
                        }
                        last.width = w;
                    }
                    "MarkerSize" => {
                        let ms = val.as_f64().ok_or_else(|| {
                            rt_error(
                                "Adytum:InvalidArgument",
                                format!("{who}: MarkerSize must be a number"),
                            )
                        })?;
                        if !ms.is_finite() || ms <= 0.0 {
                            return Err(rt_error(
                                "Adytum:InvalidArgument",
                                format!("{who}: MarkerSize must be positive"),
                            ));
                        }
                        last.marker_size = ms;
                    }
                    "Color" => {
                        last.color_exact = color_exact_of(val);
                        let c = parse_color_value(val).ok_or_else(|| {
                            rt_error(
                                "Adytum:InvalidArgument",
                                format!(
                                    "{who}: Color must be an RGB triplet in [0,1] or a hex string"
                                ),
                            )
                        })?;
                        last.color_rgb = c;
                        if let Some(flag) = explicit_colors.last_mut() {
                            *flag = true;
                        }
                    }
                    "LineStyle" => {
                        last.style = parse_style_value(val).ok_or_else(|| {
                            rt_error(
                                "Adytum:InvalidArgument",
                                format!("{who}: LineStyle must be '-', '--', ':' or '-.'"),
                            )
                        })?;
                    }
                    "Marker" => {
                        let name = text_of_v(val);
                        last.marker = marker_from_name(&name).ok_or_else(|| {
                            rt_error(
                                "Adytum:InvalidArgument",
                                format!("{who}: unknown Marker value"),
                            )
                        })?;
                    }
                    "DisplayName" => {
                        let name = text_of_v(val);
                        last.tag = name;
                    }
                    _ => {}
                }
                i += 2;
                continue;
            }
            match parse_plot_format(&text) {
                Some((c, st, m)) => {
                    let Some(last) = series.last_mut() else {
                        return Err(rt_error(
                            "Adytum:InvalidCall",
                            format!("{who}: format string '{text}' given before any data"),
                        ));
                    };
                    if let Some(c) = c {
                        last.color_rgb = c;
                        last.color_exact = None;
                        if let Some(flag) = explicit_colors.last_mut() {
                            *flag = true;
                        }
                    }
                    if let Some(st) = st {
                        last.style = st;
                    }
                    if let Some(m) = m {
                        last.marker = m;
                    }
                }
                None => {
                    return Err(rt_error(
                        "Adytum:InvalidProperty",
                        format!("{who}: unknown property or format string '{text}'"),
                    ));
                }
            }
            i += 1;
            continue;
        }
        let dims = arg.dims();
        let (nrows, ncols) = (dims.rows(), dims.cols());
        let vec = real_vec(arg)?;
        if nrows > 1 && ncols > 1 {
            // A matrix argument plots one line per column.
            if let Some(x) = pending.take() {
                if x.len() != nrows {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        format!("{who}: x and y must have the same number of elements"),
                    ));
                }
                for c in 0..ncols {
                    let col: Vec<f64> = (0..nrows).map(|r| vec[c * nrows + r]).collect();
                    series.push(Line::new(x.clone(), col, 0));
                    explicit_colors.push(false);
                }
            } else {
                let xs: Vec<f64> = (1..=nrows).map(|k| k as f64).collect();
                for c in 0..ncols {
                    let col: Vec<f64> = (0..nrows).map(|r| vec[c * nrows + r]).collect();
                    series.push(Line::new(xs.clone(), col, 0));
                    explicit_colors.push(false);
                }
            }
        } else if let Some(y) = pending.take() {
            if y.len() != vec.len() {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    format!("{who}: x and y must have the same number of elements"),
                ));
            }
            series.push(Line::new(y, vec, 0));
            explicit_colors.push(false);
        } else {
            pending = Some(vec);
        }
        i += 1;
    }
    if let Some(px) = pending.take() {
        push_y(px, &mut series, &mut explicit_colors);
    }
    if series.is_empty() {
        return Err(rt_error(
            "Adytum:InvalidCall",
            format!("{who}: not enough input arguments"),
        ));
    }
    Ok(series.into_iter().zip(explicit_colors).collect())
}

/// Builtin `plot`: line plots with format strings and Name-Value styling.
pub fn plot(args: &[Value]) -> R {
    let series = parse_plot_series("plot", args)?;
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let hold = current_figure_mut(&mut st).map(|f| f.hold).unwrap_or(false);
    let count = series.len();
    let start_id;
    if let Some(fig) = current_figure_mut(&mut st) {
        let axes = fig.cur_mut();
        if !hold {
            axes.clear_series();
        }
        let base = axes.lines.len() + axes.points.len() + axes.bars.len();
        start_id = axes.lines.len() + 1;
        for (k, (mut line, explicit)) in series.into_iter().enumerate() {
            let idx = (base + k) % PALETTE.len();
            line.color = idx;
            if !explicit {
                line.color_rgb = palette_rgb(idx);
            }
            axes.lines.push(line);
        }
    } else {
        start_id = 1;
    }
    Ok(line_handles_value(start_id as f64, count))
}

/// Struct array of `count` line handles starting at `first_id` (scalar for 1).
fn line_handles_value(first_id: f64, count: usize) -> Value {
    let count = count.max(1);
    let dims = if count == 1 {
        adytum_core::Dims::scalar()
    } else {
        adytum_core::Dims::matrix(1, count)
    };
    let mut data = Vec::with_capacity(count * 2);
    for k in 0..count {
        data.push(Value::Char(adytum_core::CharArray::row("line")));
        data.push(Value::scalar(first_id + k as f64));
    }
    Value::Struct(adytum_core::StructArray::from_column_major(
        dims,
        vec!["Type".to_string(), "Id".to_string()],
        data,
    ))
}

/// Builtin `line(x, y, ...)`: appends a styled line without clearing the axes
/// (ignores `hold`).
pub fn line(args: &[Value]) -> R {
    let series = parse_plot_series("line", args)?;
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(fig) = current_figure_mut(&mut st) {
        let axes = fig.cur_mut();
        let base = axes.lines.len() + axes.points.len() + axes.bars.len();
        for (k, (mut l, explicit)) in series.into_iter().enumerate() {
            let idx = (base + k) % PALETTE.len();
            l.color = idx;
            if !explicit {
                l.color_rgb = palette_rgb(idx);
            }
            axes.lines.push(l);
        }
    }
    let id = current_figure_mut(&mut st)
        .map(|f| f.cur_mut().lines.len() as f64)
        .unwrap_or(1.0);
    Ok(graphics_handle_id("line", id))
}

/// Parses trailing Name-Value pairs into (lowercase name, value) pairs.
fn collect_nv(
    who: &str,
    args: &[Value],
    start: usize,
) -> Result<Vec<(String, Value)>, AdytumError> {
    let mut out = Vec::new();
    let mut i = start;
    while i + 1 < args.len() {
        let key = text_of(&args[i]).to_ascii_lowercase();
        if key.is_empty() {
            return Err(rt_error(
                "Adytum:InvalidProperty",
                format!("{who}: property name must be text"),
            ));
        }
        out.push((key, args[i + 1].clone()));
        i += 2;
    }
    if start < args.len() && i < args.len() && (args.len() - start) % 2 != 0 {
        return Err(rt_error(
            "Adytum:InvalidProperty",
            format!("{who}: property name without a value"),
        ));
    }
    Ok(out)
}

/// Builtin `text(x, y, str, Name, Value, ...)`: draws text at data coords.
pub fn text(args: &[Value]) -> R {
    if args.len() < 3 {
        return Err(rt_error("Adytum:InvalidCall", "text: expected (x, y, str)"));
    }
    let x = args[0]
        .as_f64()
        .ok_or_else(|| rt_error("Adytum:InvalidArgument", "text: x must be numeric"))?;
    let y = args[1]
        .as_f64()
        .ok_or_else(|| rt_error("Adytum:InvalidArgument", "text: y must be numeric"))?;
    let label = text_of(&args[2]);
    let mut size = 10.0f64;
    let mut color = [0u8, 0, 0];
    for (key, val) in collect_nv("text", args, 3)? {
        match key.as_str() {
            "fontsize" => {
                size = val.as_f64().filter(|s| *s > 0.0).ok_or_else(|| {
                    rt_error("Adytum:InvalidArgument", "text: FontSize must be positive")
                })?;
            }
            "color" => {
                color = parse_colorish(&val).ok_or_else(|| {
                    rt_error("Adytum:InvalidArgument", "text: invalid Color value")
                })?;
            }
            other => {
                return Err(rt_error(
                    "Adytum:InvalidProperty",
                    format!("text: unknown property '{other}'"),
                ));
            }
        }
    }
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(fig) = current_figure_mut(&mut st) {
        fig.cur_mut().texts.push(TextItem {
            x,
            y,
            text: label,
            size,
            color,
        });
    }
    let id = current_figure_mut(&mut st)
        .map(|f| f.cur_mut().texts.len() as f64)
        .unwrap_or(1.0);
    Ok(graphics_handle_id("text", id))
}

/// Builtin `rectangle('Position', [x y w h], ...)`.
pub fn rectangle(args: &[Value]) -> R {
    let pairs = collect_nv("rectangle", args, 0)?;
    let mut pos: Option<[f64; 4]> = None;
    let mut curvature = [0.0f64, 0.0];
    let mut face: Option<[u8; 3]> = None;
    let mut edge: Option<[u8; 3]> = Some([0, 0, 0]);
    for (key, val) in pairs {
        match key.as_str() {
            "position" => {
                let v = vector_f64(&val).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidArgument",
                        "rectangle: Position must be numeric",
                    )
                })?;
                if v.len() < 4 {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "rectangle: Position must be [x y w h]",
                    ));
                }
                pos = Some([v[0], v[1], v[2], v[3]]);
            }
            "curvature" => {
                let v = vector_f64(&val).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidArgument",
                        "rectangle: Curvature must be numeric",
                    )
                })?;
                curvature = match v.len() {
                    0 => [0.0, 0.0],
                    1 => [v[0], v[0]],
                    _ => [v[0], v[1]],
                };
            }
            "facecolor" => {
                let txt = text_of(&val).to_ascii_lowercase();
                face = if txt == "none" {
                    None
                } else {
                    Some(parse_colorish(&val).ok_or_else(|| {
                        rt_error("Adytum:InvalidArgument", "rectangle: invalid FaceColor")
                    })?)
                };
            }
            "edgecolor" => {
                let txt = text_of(&val).to_ascii_lowercase();
                edge = if txt == "none" {
                    None
                } else {
                    Some(parse_colorish(&val).ok_or_else(|| {
                        rt_error("Adytum:InvalidArgument", "rectangle: invalid EdgeColor")
                    })?)
                };
            }
            other => {
                return Err(rt_error(
                    "Adytum:InvalidProperty",
                    format!("rectangle: unknown property '{other}'"),
                ));
            }
        }
    }
    let pos = pos.ok_or_else(|| {
        rt_error(
            "Adytum:InvalidArgument",
            "rectangle: 'Position' is required",
        )
    })?;
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(fig) = current_figure_mut(&mut st) {
        fig.cur_mut().shapes.push(RectShape {
            x: pos[0],
            y: pos[1],
            w: pos[2],
            h: pos[3],
            curvature,
            face,
            edge,
        });
    }
    let id = current_figure_mut(&mut st)
        .map(|f| f.cur_mut().shapes.len() as f64)
        .unwrap_or(1.0);
    Ok(graphics_handle_id("rectangle", id))
}

/// Builtin `annotation(kind, ...)`: figure-coordinate textbox / textarrow.
pub fn annotation(args: &[Value]) -> R {
    if args.len() < 2 {
        return Err(rt_error(
            "Adytum:InvalidCall",
            "annotation: expected (type, position, ...)",
        ));
    }
    let kind = text_of(&args[0]).to_ascii_lowercase();
    let mut label = String::new();
    let mut size = 10.0f64;
    let mut color = [0u8, 0, 0];
    let ann = match kind.as_str() {
        "textbox" => {
            let v = vector_f64(&args[1]).ok_or_else(|| {
                rt_error(
                    "Adytum:InvalidArgument",
                    "annotation: position must be numeric",
                )
            })?;
            if v.len() < 4 {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    "annotation: textbox position must be [x y w h]",
                ));
            }
            let (x, y, w, h) = (v[0], v[1], v[2], v[3]);
            for (key, val) in collect_nv("annotation", args, 2)? {
                match key.as_str() {
                    "string" => label = text_of(&val),
                    "fontsize" => {
                        size = val.as_f64().unwrap_or(10.0);
                    }
                    "color" => {
                        color = parse_colorish(&val).unwrap_or([0, 0, 0]);
                    }
                    other => {
                        return Err(rt_error(
                            "Adytum:InvalidProperty",
                            format!("annotation: unknown property '{other}'"),
                        ));
                    }
                }
            }
            Annotation::Textbox {
                x,
                y,
                w,
                h,
                text: label,
                size,
                color,
            }
        }
        "textarrow" => {
            if args.len() < 3 {
                return Err(rt_error(
                    "Adytum:InvalidCall",
                    "annotation: textarrow needs x and y endpoints",
                ));
            }
            let xs = vector_f64(&args[1]).ok_or_else(|| {
                rt_error(
                    "Adytum:InvalidArgument",
                    "annotation: x endpoints must be numeric",
                )
            })?;
            let ys = vector_f64(&args[2]).ok_or_else(|| {
                rt_error(
                    "Adytum:InvalidArgument",
                    "annotation: y endpoints must be numeric",
                )
            })?;
            if xs.len() < 2 || ys.len() < 2 {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    "annotation: textarrow endpoints must have two elements",
                ));
            }
            let (x1, y1, x2, y2) = (xs[0], ys[0], xs[1], ys[1]);
            for (key, val) in collect_nv("annotation", args, 3)? {
                match key.as_str() {
                    "string" => label = text_of(&val),
                    "fontsize" => size = val.as_f64().unwrap_or(10.0),
                    "color" => color = parse_colorish(&val).unwrap_or([0, 0, 0]),
                    other => {
                        return Err(rt_error(
                            "Adytum:InvalidProperty",
                            format!("annotation: unknown property '{other}'"),
                        ));
                    }
                }
            }
            Annotation::TextArrow {
                x1,
                y1,
                x2,
                y2,
                text: label,
                size,
                color,
            }
        }
        other => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                format!("annotation: unsupported type '{other}'"),
            ));
        }
    };
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(fig) = current_figure_mut(&mut st) {
        fig.annotations.push(ann);
    }
    let id = current_figure_mut(&mut st)
        .map(|f| f.annotations.len() as f64)
        .unwrap_or(1.0);
    Ok(graphics_handle_id("annotation", id))
}

fn lim_value(v: Option<(f64, f64)>) -> Value {
    match v {
        Some((a, b)) => Value::Double(adytum_core::NumericArray::from_column_major(
            adytum_core::Dims::matrix(1, 2),
            vec![a, b],
        )),
        None => Value::Double(adytum_core::NumericArray::from_column_major(
            adytum_core::Dims::empty(),
            Vec::new(),
        )),
    }
}

fn auto_ticks(lo: f64, hi: f64) -> Vec<f64> {
    if !(lo.is_finite() && hi.is_finite()) {
        return vec![0.0];
    }
    if hi <= lo {
        return vec![lo];
    }
    let span = hi - lo;
    let raw = span / 4.0;
    let mag = 10f64.powf(raw.log10().floor());
    let norm = raw / mag;
    let step = if norm <= 1.0 {
        1.0
    } else if norm <= 2.0 {
        2.0
    } else if norm <= 5.0 {
        5.0
    } else {
        10.0
    } * mag;
    let mut out = Vec::new();
    let start = (lo / step).ceil() * step;
    let mut v = start;
    while v <= hi + step * 1e-9 && out.len() < 64 {
        out.push(v);
        v += step;
    }
    if out.is_empty() {
        out.push(lo);
    }
    out
}

fn ticks_value(v: Option<&Vec<f64>>) -> Value {
    match v {
        Some(vals) => Value::Double(adytum_core::NumericArray::from_column_major(
            adytum_core::Dims::matrix(1, vals.len()),
            vals.clone(),
        )),
        None => Value::Double(adytum_core::NumericArray::from_column_major(
            adytum_core::Dims::empty(),
            Vec::new(),
        )),
    }
}

fn rgb_value(c: [u8; 3]) -> Value {
    rgb_value_f64([
        c[0] as f64 / 255.0,
        c[1] as f64 / 255.0,
        c[2] as f64 / 255.0,
    ])
}

fn rgb_value_f64(c: [f64; 3]) -> Value {
    Value::Double(adytum_core::NumericArray::from_column_major(
        adytum_core::Dims::matrix(1, 3),
        vec![c[0], c[1], c[2]],
    ))
}

fn object_type(v: &Value) -> String {
    match v {
        Value::Struct(st) => st
            .slot_of("Type")
            .and_then(|i| st.data().get(i))
            .map(text_of)
            .unwrap_or_else(|| "axes".to_string())
            .to_ascii_lowercase(),
        _ => "figure".to_string(),
    }
}

fn parse_limits(who: &str, prop: &str, v: &Value) -> Result<(f64, f64), AdytumError> {
    let lim = vector_f64(v).ok_or_else(|| {
        rt_error(
            "Adytum:InvalidArgument",
            format!("{who}: {prop} must be a numeric [min max] vector"),
        )
    })?;
    if lim.len() != 2 || !lim[0].is_finite() || !lim[1].is_finite() || lim[0] >= lim[1] {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            format!("{who}: {prop} must be [min max] with min < max"),
        ));
    }
    Ok((lim[0], lim[1]))
}

/// Builtin `set(obj, 'Prop', Val, ...)`: sets properties on the current axes
/// or figure (`gca` struct or `gcf`/numeric figure handle).
pub fn set_fn(args: &[Value]) -> R {
    if args.len() < 2 {
        return Err(rt_error(
            "Adytum:InvalidCall",
            "set: expected (object, 'Property', Value, ...)",
        ));
    }
    let ty = object_type(&args[0]);
    // `set(obj, struct)`: property/value pairs from a scalar struct.
    let pairs: Vec<(String, Value)> = if args.len() == 2 {
        match &args[1] {
            Value::Struct(st) if st.numel() == 1 => st
                .fields()
                .iter()
                .cloned()
                .zip(st.data().iter().cloned())
                .map(|(k, v)| (k.to_ascii_lowercase(), v))
                .collect(),
            _ => {
                return Err(rt_error(
                    "Adytum:InvalidCall",
                    "set: expected (object, 'Property', Value, ...)",
                ));
            }
        }
    } else {
        collect_nv("set", args, 1)?
    };
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(id) = args[0].as_f64() {
        if id >= 1.0 && id.fract() == 0.0 && st.figures.iter().any(|(i, _)| *i == id as usize) {
            st.current = id as usize;
        }
    }
    if ty == "axes" {
        select_axes_from_handle(&mut st, &args[0]);
    }
    let Some(fig) = current_figure_mut(&mut st) else {
        return Ok(Value::empty_double());
    };
    match ty.as_str() {
        "figure" => {
            for (key, val) in pairs {
                match key.as_str() {
                    "name" => fig.name = text_of(&val),
                    "visible" => {
                        fig.visible = !text_of(&val).eq_ignore_ascii_case("off");
                    }
                    "tag" => fig.tag = text_of(&val),
                    "userdata" => fig.userdata = Some(val.clone()),
                    "nextplot" => {}
                    "color" => {
                        if let Value::Double(a) = &val {
                            let d = a.data();
                            if d.len() == 3 && d.iter().all(|x| (0.0..=1.0).contains(x)) {
                                fig.color = [d[0], d[1], d[2]];
                                continue;
                            }
                        }
                        let c = parse_colorish(&val).ok_or_else(|| {
                            rt_error("Adytum:InvalidArgument", "set: invalid figure Color")
                        })?;
                        fig.color = [
                            c[0] as f64 / 255.0,
                            c[1] as f64 / 255.0,
                            c[2] as f64 / 255.0,
                        ];
                    }
                    "position" => {
                        let v = vector_f64(&val).ok_or_else(|| {
                            rt_error(
                                "Adytum:InvalidArgument",
                                "set: figure Position must be [x y w h]",
                            )
                        })?;
                        if v.len() != 4 {
                            return Err(rt_error(
                                "Adytum:InvalidArgument",
                                "set: figure Position must be [x y w h]",
                            ));
                        }
                        fig.position = [v[0], v[1], v[2], v[3]];
                    }
                    other => {
                        return Err(rt_error(
                            "Adytum:InvalidProperty",
                            format!("set: unknown figure property '{other}'"),
                        ));
                    }
                }
            }
        }
        "axes" => {
            let ax = fig.cur_mut();
            for (key, val) in pairs {
                match key.as_str() {
                    "xlim" => ax.xlim = Some(parse_limits("set", "XLim", &val)?),
                    "ylim" => ax.ylim = Some(parse_limits("set", "YLim", &val)?),
                    "zlim" => ax.zlim = Some(parse_limits("set", "ZLim", &val)?),
                    "clim" => ax.clim = Some(parse_limits("set", "CLim", &val)?),
                    "xtick" => {
                        let vals = vector_f64(&val).ok_or_else(|| {
                            rt_error(
                                "Adytum:InvalidArgument",
                                "set: XTick must be a numeric vector",
                            )
                        })?;
                        ax.xticks = Some(vals);
                    }
                    "ytick" => {
                        let vals = vector_f64(&val).ok_or_else(|| {
                            rt_error(
                                "Adytum:InvalidArgument",
                                "set: YTick must be a numeric vector",
                            )
                        })?;
                        ax.yticks = Some(vals);
                    }
                    "fontsize" => {
                        let size = val.as_f64().filter(|s| *s > 0.0).ok_or_else(|| {
                            rt_error(
                                "Adytum:InvalidArgument",
                                "set: FontSize must be a positive number",
                            )
                        })?;
                        ax.font_size = Some(size);
                    }
                    "title" => ax.title = text_of(&val),
                    "xlabel" => ax.xlabel = text_of(&val),
                    "ylabel" => ax.ylabel = text_of(&val),
                    "xgrid" | "ygrid" => {
                        let on = match &val {
                            Value::Char(a) => a.as_string().eq_ignore_ascii_case("on"),
                            Value::String(a) => a
                                .data()
                                .first()
                                .is_some_and(|t| t.eq_ignore_ascii_case("on")),
                            other => other.as_bool().unwrap_or(false),
                        };
                        ax.grid = on;
                    }
                    "box" => {
                        let on = match &val {
                            Value::Char(a) => a.as_string().eq_ignore_ascii_case("on"),
                            Value::String(a) => a
                                .data()
                                .first()
                                .is_some_and(|t| t.eq_ignore_ascii_case("on")),
                            other => other.as_bool().unwrap_or(false),
                        };
                        ax.box_on = on;
                    }
                    "position" => {
                        let v = vector_f64(&val).ok_or_else(|| {
                            rt_error(
                                "Adytum:InvalidArgument",
                                "set: axes Position must be [x y w h]",
                            )
                        })?;
                        if v.len() != 4 {
                            return Err(rt_error(
                                "Adytum:InvalidArgument",
                                "set: axes Position must be [x y w h]",
                            ));
                        }
                        ax.position = Some([v[0], v[1], v[2], v[3]]);
                    }
                    "visible" => {
                        let off = match &val {
                            Value::Char(a) => a.as_string().eq_ignore_ascii_case("off"),
                            Value::String(a) => a
                                .data()
                                .first()
                                .is_some_and(|t| t.eq_ignore_ascii_case("off")),
                            other => !other.as_bool().unwrap_or(true),
                        };
                        ax.visible_off = off;
                    }
                    "xdir" => {}
                    "xscale" => ax.xscale = Some(text_of(&val).to_ascii_lowercase()),
                    "yscale" => ax.yscale = Some(text_of(&val).to_ascii_lowercase()),
                    "tag" => ax.tag = text_of(&val),
                    "userdata" => ax.userdata = Some(val.clone()),
                    "units" => ax.units = Some(text_of(&val)),
                    "nextplot" => ax.nextplot = Some(text_of(&val)),
                    "color" => {
                        if let Some(c) = color_exact_of(&val) {
                            ax.ax_color = Some(c);
                        } else if let Some(c) = parse_colorish(&val) {
                            ax.ax_color = Some([
                                c[0] as f64 / 255.0,
                                c[1] as f64 / 255.0,
                                c[2] as f64 / 255.0,
                            ]);
                        }
                    }
                    "dataaspectratio" => {
                        if let Some(v) = vector_f64(&val) {
                            if v.len() == 3 {
                                ax.data_aspect = Some([v[0], v[1], v[2]]);
                            }
                        }
                    }
                    "xticklabel" => ax.xticklabel = Some(val.clone()),
                    "yticklabel" => ax.yticklabel = Some(val.clone()),
                    "zlabel" => {}
                    "children" => {
                        return Err(rt_error(
                            "Adytum:InvalidProperty",
                            "set: Children is read-only",
                        ));
                    }
                    other => {
                        return Err(rt_error(
                            "Adytum:InvalidProperty",
                            format!("set: unknown axes property '{other}'"),
                        ));
                    }
                }
            }
        }
        "scatter" => {
            let id = handle_id(&args[0]).unwrap_or(0.0) as usize;
            let ax = fig.cur_mut();
            let idx = if id == 0 {
                ax.points.len().saturating_sub(1)
            } else {
                id - 1
            };
            let Some(pt) = ax.points.get_mut(idx) else {
                return Err(rt_error(
                    "Adytum:InvalidProperty",
                    "set: invalid scatter handle",
                ));
            };
            for (key, val) in pairs {
                match key.as_str() {
                    "sizedata" => {
                        let values = vector_f64(&val).ok_or_else(|| {
                            rt_error("Adytum:InvalidArgument", "set: SizeData must be numeric")
                        })?;
                        if values.is_empty() {
                            pt.size_data.clear();
                        } else if values.len() == 1 {
                            pt.size_data = vec![values[0]; pt.xs.len()];
                            pt.marker_size = values[0];
                        } else if values.len() == pt.xs.len() {
                            pt.size_data = values.clone();
                            pt.marker_size = values[0];
                        } else {
                            return Err(rt_error(
                                "Adytum:InvalidArgument",
                                "set: SizeData must be a scalar or match the number of points",
                            ));
                        }
                    }
                    "markersize" => {
                        let ms = val.as_f64().filter(|m| *m > 0.0).ok_or_else(|| {
                            rt_error("Adytum:InvalidArgument", "set: MarkerSize must be positive")
                        })?;
                        pt.marker_size = ms;
                        pt.size_data.clear();
                    }
                    "marker" => {
                        let name = text_of(&val);
                        pt.marker = marker_from_name(&name).ok_or_else(|| {
                            rt_error("Adytum:InvalidArgument", "set: unknown Marker value")
                        })?;
                    }
                    "color" | "markerfacecolor" => {
                        pt.color_rgb = parse_colorish(&val).ok_or_else(|| {
                            rt_error("Adytum:InvalidArgument", "set: invalid scatter Color")
                        })?;
                    }
                    "tag" | "displayname" => {}
                    other => {
                        return Err(rt_error(
                            "Adytum:InvalidProperty",
                            format!("set: unknown scatter property '{other}'"),
                        ));
                    }
                }
            }
        }
        "line" => {
            let id = handle_id(&args[0]).unwrap_or(0.0) as usize;
            let ax = fig.cur_mut();
            let idx = if id == 0 {
                ax.lines.len().saturating_sub(1)
            } else {
                id - 1
            };
            let Some(line) = ax.lines.get_mut(idx) else {
                return Err(rt_error(
                    "Adytum:InvalidProperty",
                    "set: invalid line handle",
                ));
            };
            for (key, val) in pairs {
                match key.as_str() {
                    "color" => {
                        line.color_exact = color_exact_of(&val);
                        line.color_rgb = parse_colorish(&val).ok_or_else(|| {
                            rt_error("Adytum:InvalidArgument", "set: invalid line Color")
                        })?;
                    }
                    "linewidth" => {
                        let w = val.as_f64().filter(|w| *w > 0.0).ok_or_else(|| {
                            rt_error("Adytum:InvalidArgument", "set: LineWidth must be positive")
                        })?;
                        line.width = w;
                    }
                    "linestyle" => {
                        line.style = parse_style_value(&val).ok_or_else(|| {
                            rt_error(
                                "Adytum:InvalidArgument",
                                "set: LineStyle must be '-', '--', ':' or '-.'",
                            )
                        })?;
                    }
                    "marker" => {
                        let name = text_of(&val);
                        line.marker = marker_from_name(&name).ok_or_else(|| {
                            rt_error("Adytum:InvalidArgument", "set: unknown Marker value")
                        })?;
                    }
                    "markersize" => {
                        let ms = val.as_f64().filter(|m| *m > 0.0).ok_or_else(|| {
                            rt_error("Adytum:InvalidArgument", "set: MarkerSize must be positive")
                        })?;
                        line.marker_size = ms;
                    }
                    "tag" => {
                        line.tag = text_of(&val);
                    }
                    "displayname" => {
                        line.tag = text_of(&val);
                    }
                    "xdata" => {
                        if let Ok(v) = real_vec(&val) {
                            line.xs = v;
                        }
                    }
                    "ydata" => {
                        if let Ok(v) = real_vec(&val) {
                            line.ys = v;
                        }
                    }
                    "zdata" => {}
                    "visible" => {}
                    "parent" => {}
                    "userdata" => {}
                    "handlevisibility" => {}
                    other => {
                        return Err(rt_error(
                            "Adytum:InvalidProperty",
                            format!("set: unknown line property '{other}'"),
                        ));
                    }
                }
            }
        }
        "text" => {
            let ax = fig.cur_mut();
            if let Some(role) = text_handle_role_of(&args[0]) {
                for (key, val) in pairs {
                    match key.as_str() {
                        "string" => {
                            let t = text_of(&val);
                            match role.as_str() {
                                "XLabel" => ax.xlabel = t,
                                "YLabel" => ax.ylabel = t,
                                "ZLabel" => ax.zlabel = t,
                                _ => ax.title = t,
                            }
                        }
                        "fontsize" => {
                            let v = val.as_f64().filter(|s| *s > 0.0).ok_or_else(|| {
                                rt_error("Adytum:InvalidArgument", "set: FontSize must be positive")
                            })?;
                            match role.as_str() {
                                "XLabel" => ax.xlabel_fs = Some(v),
                                "YLabel" => ax.ylabel_fs = Some(v),
                                "ZLabel" => ax.zlabel_fs = Some(v),
                                _ => ax.title_fs = Some(v),
                            }
                        }
                        other => {
                            return Err(rt_error(
                                "Adytum:InvalidProperty",
                                format!("set: unknown text property '{other}'"),
                            ));
                        }
                    }
                }
                return Ok(Value::empty_double());
            }
            let id = handle_id(&args[0]).unwrap_or(0.0) as usize;
            let idx = if id == 0 {
                ax.texts.len().saturating_sub(1)
            } else {
                id - 1
            };
            let Some(t) = ax.texts.get_mut(idx) else {
                return Err(rt_error(
                    "Adytum:InvalidProperty",
                    "set: invalid text handle",
                ));
            };
            for (key, val) in pairs {
                match key.as_str() {
                    "fontsize" => {
                        t.size = val.as_f64().filter(|s| *s > 0.0).ok_or_else(|| {
                            rt_error("Adytum:InvalidArgument", "set: FontSize must be positive")
                        })?;
                    }
                    "string" => {
                        t.text = text_of(&val);
                    }
                    "color" => {
                        t.color = parse_colorish(&val).ok_or_else(|| {
                            rt_error("Adytum:InvalidArgument", "set: invalid Color")
                        })?;
                    }
                    "position" => {
                        if let Some(v) = vector_f64(&val) {
                            if v.len() >= 2 {
                                t.x = v[0];
                                t.y = v[1];
                            }
                        }
                    }
                    other => {
                        return Err(rt_error(
                            "Adytum:InvalidProperty",
                            format!("set: unknown text property '{other}'"),
                        ));
                    }
                }
            }
        }
        other => {
            return Err(rt_error(
                "Adytum:InvalidProperty",
                format!("set: unsupported object type '{other}'"),
            ));
        }
    }
    Ok(Value::empty_double())
}

fn row_vec_value(data: &[f64]) -> Value {
    Value::Double(adytum_core::NumericArray::from_column_major(
        adytum_core::Dims::matrix(1, data.len()),
        data.to_vec(),
    ))
}

fn struct_slot_value(v: &Value, name: &str) -> Option<Value> {
    let Value::Struct(st) = v else {
        return None;
    };
    let slot = st.slot_of(name)?;
    st.data().get(slot).cloned()
}

fn get_all_props(handle: &Value, ty: &str, fig: &Figure) -> R {
    let ax = fig
        .axes
        .get(fig.current.min(fig.axes.len().saturating_sub(1)));
    match ty {
        "line" => {
            let id = handle_id(handle).unwrap_or(0.0) as usize;
            let idx = if id == 0 {
                ax.map(|a| a.lines.len().saturating_sub(1)).unwrap_or(0)
            } else {
                id - 1
            };
            let line = ax
                .and_then(|a| a.lines.get(idx))
                .ok_or_else(|| rt_error("Adytum:InvalidProperty", "get: invalid line handle"))?;
            let style = match line.style {
                LineStyle::Solid => "-",
                LineStyle::Dashed => "--",
                LineStyle::Dotted => ":",
                LineStyle::DashDot => "-.",
            };
            let marker = match line.marker {
                Marker::None => "none",
                Marker::Circle => "o",
                Marker::Square => "s",
                Marker::Diamond => "d",
                Marker::Plus => "+",
            };
            Ok(Value::Struct(adytum_core::StructArray::from_column_major(
                adytum_core::Dims::scalar(),
                vec![
                    "Type".into(),
                    "Color".into(),
                    "LineWidth".into(),
                    "LineStyle".into(),
                    "Marker".into(),
                    "MarkerSize".into(),
                    "XData".into(),
                    "YData".into(),
                ],
                vec![
                    Value::Char(adytum_core::CharArray::row("line")),
                    rgb_value(line.color_rgb),
                    Value::scalar(line.width),
                    Value::Char(adytum_core::CharArray::row(style)),
                    Value::Char(adytum_core::CharArray::row(marker)),
                    Value::scalar(line.marker_size),
                    row_vec_value(&line.xs),
                    row_vec_value(&line.ys),
                ],
            )))
        }
        "axes" => {
            let Some(ax) = ax else {
                return Ok(Value::empty_double());
            };
            let tb = tight_bounds(ax);
            let xlim = ax.xlim.unwrap_or((tb[0], tb[1]));
            let ylim = ax.ylim.unwrap_or((tb[2], tb[3]));
            Ok(Value::Struct(adytum_core::StructArray::from_column_major(
                adytum_core::Dims::scalar(),
                vec![
                    "Type".into(),
                    "Title".into(),
                    "XLabel".into(),
                    "YLabel".into(),
                    "XLim".into(),
                    "YLim".into(),
                    "XGrid".into(),
                    "YGrid".into(),
                    "Box".into(),
                    "Position".into(),
                    "FontSize".into(),
                ],
                vec![
                    Value::Char(adytum_core::CharArray::row("axes")),
                    text_handle_value(&ax.title),
                    text_handle_value(&ax.xlabel),
                    text_handle_value(&ax.ylabel),
                    lim_value(Some(xlim)),
                    lim_value(Some(ylim)),
                    Value::Char(adytum_core::CharArray::row(if ax.grid {
                        "on"
                    } else {
                        "off"
                    })),
                    Value::Char(adytum_core::CharArray::row(if ax.grid {
                        "on"
                    } else {
                        "off"
                    })),
                    Value::Char(adytum_core::CharArray::row(if ax.box_on {
                        "on"
                    } else {
                        "off"
                    })),
                    Value::Double(adytum_core::NumericArray::from_column_major(
                        adytum_core::Dims::matrix(1, 4),
                        vec![0.13, 0.11, 0.775, 0.815],
                    )),
                    Value::scalar(ax.font_size.unwrap_or(10.0)),
                ],
            )))
        }
        "figure" => Ok(Value::Struct(adytum_core::StructArray::from_column_major(
            adytum_core::Dims::scalar(),
            vec!["Type".into(), "Name".into(), "Color".into()],
            vec![
                Value::Char(adytum_core::CharArray::row("figure")),
                Value::Char(adytum_core::CharArray::row(&fig.name)),
                rgb_value_f64(fig.color),
            ],
        ))),
        "histogram" => {
            let counts = struct_slot_value(handle, "Counts").unwrap_or_else(|| row_vec_value(&[]));
            Ok(Value::Struct(adytum_core::StructArray::from_column_major(
                adytum_core::Dims::scalar(),
                vec!["Type".into(), "Counts".into()],
                vec![
                    Value::Char(adytum_core::CharArray::row("histogram")),
                    counts,
                ],
            )))
        }
        "scatter" => {
            let id = handle_id(handle).unwrap_or(0.0) as usize;
            let idx = if id == 0 {
                ax.map(|a| a.points.len().saturating_sub(1)).unwrap_or(0)
            } else {
                id - 1
            };
            let p = ax
                .and_then(|a| a.points.get(idx))
                .ok_or_else(|| rt_error("Adytum:InvalidProperty", "get: invalid scatter handle"))?;
            let marker = match p.marker {
                Marker::None => "none",
                Marker::Circle => "o",
                Marker::Square => "s",
                Marker::Diamond => "d",
                Marker::Plus => "+",
            };
            Ok(Value::Struct(adytum_core::StructArray::from_column_major(
                adytum_core::Dims::scalar(),
                vec![
                    "Type".into(),
                    "XData".into(),
                    "YData".into(),
                    "SizeData".into(),
                    "MarkerSize".into(),
                    "Marker".into(),
                    "Color".into(),
                ],
                vec![
                    Value::Char(adytum_core::CharArray::row("scatter")),
                    row_vec_value(&p.xs),
                    row_vec_value(&p.ys),
                    row_vec_value(&p.sizes()),
                    Value::scalar(p.marker_size),
                    Value::Char(adytum_core::CharArray::row(marker)),
                    rgb_value(p.color_rgb),
                ],
            )))
        }
        "bar" => {
            let id = handle_id(handle).unwrap_or(0.0) as usize;
            let idx = if id == 0 {
                ax.map(|a| a.bars.len().saturating_sub(1)).unwrap_or(0)
            } else {
                id - 1
            };
            let b = ax
                .and_then(|a| a.bars.get(idx))
                .ok_or_else(|| rt_error("Adytum:InvalidProperty", "get: invalid bar handle"))?;
            let tops: Vec<f64> = (0..b.xs.len()).map(|i| b.top_at(i)).collect();
            let c = palette_rgb(b.color);
            Ok(Value::Struct(adytum_core::StructArray::from_column_major(
                adytum_core::Dims::scalar(),
                vec![
                    "Type".into(),
                    "XData".into(),
                    "YData".into(),
                    "BarWidth".into(),
                    "FaceColor".into(),
                ],
                vec![
                    Value::Char(adytum_core::CharArray::row("bar")),
                    row_vec_value(&b.xs),
                    row_vec_value(&tops),
                    Value::scalar(b.bar_width()),
                    rgb_value(c),
                ],
            )))
        }
        _ => Ok(Value::Struct(adytum_core::StructArray::from_column_major(
            adytum_core::Dims::scalar(),
            vec!["Type".into()],
            vec![Value::Char(adytum_core::CharArray::row(ty))],
        ))),
    }
}

/// Builtin `get(obj, 'Prop')` or `get(obj)` (all properties): reads properties
/// from the current axes/figure/line/histogram handle.
pub fn get_fn(args: &[Value]) -> R {
    if args.is_empty() {
        return Err(rt_error(
            "Adytum:InvalidCall",
            "get: expected an object handle",
        ));
    }
    let ty = object_type(&args[0]);
    let prop_opt = args.get(1).map(|v| text_of(v).to_ascii_lowercase());
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if ty == "axes" {
        select_axes_from_handle(&mut st, &args[0]);
    }
    let Some(fig) = current_figure_mut(&mut st) else {
        return Ok(Value::empty_double());
    };
    let Some(prop) = prop_opt else {
        return get_all_props(&args[0], &ty, fig);
    };
    match ty.as_str() {
        "figure" => match prop.as_str() {
            "name" => Ok(Value::Char(adytum_core::CharArray::row(&fig.name))),
            "color" => Ok(rgb_value_f64(fig.color)),
            "visible" => Ok(Value::Char(adytum_core::CharArray::row(if fig.visible {
                "on"
            } else {
                "off"
            }))),
            "number" => Ok(Value::scalar(fig.number as f64)),
            "tag" => Ok(Value::Char(adytum_core::CharArray::row(&fig.tag))),
            "userdata" => Ok(fig.userdata.clone().unwrap_or_else(Value::empty_double)),
            "currentaxes" => Ok(axes_handle_value(fig.number, fig.current)),
            "colormap" => Ok(fig
                .axes
                .get(fig.current.min(fig.axes.len().saturating_sub(1)))
                .map(|ax| ax.cmap.to_value())
                .unwrap_or_else(Value::empty_double)),
            "children" => Ok(Value::Struct(adytum_core::StructArray::from_column_major(
                adytum_core::Dims::matrix(fig.axes.len(), 1),
                vec!["Type".to_string(), "Id".to_string()],
                fig.axes
                    .iter()
                    .enumerate()
                    .flat_map(|(i, _)| {
                        [
                            Value::Char(adytum_core::CharArray::row("axes")),
                            Value::scalar((i as f64) + 1.0),
                        ]
                    })
                    .collect(),
            ))),
            "position" => Ok(Value::Double(adytum_core::NumericArray::from_column_major(
                adytum_core::Dims::matrix(1, 4),
                vec![
                    fig.position[0],
                    fig.position[1],
                    fig.position[2],
                    fig.position[3],
                ],
            ))),
            "type" => Ok(Value::Char(adytum_core::CharArray::row("figure"))),
            other => Err(rt_error(
                "Adytum:InvalidProperty",
                format!("get: unknown figure property '{other}'"),
            )),
        },
        "axes" => {
            let ax = fig.cur_mut();
            let _children = ax.lines.len()
                + ax.points.len()
                + ax.bars.len()
                + ax.lines3d.len()
                + ax.texts.len();
            match prop.as_str() {
                "xlim" => {
                    let lim = tight_bounds(ax);
                    Ok(lim_value(Some((lim[0], lim[1]))))
                }
                "ylim" => {
                    let lim = tight_bounds(ax);
                    Ok(lim_value(Some((lim[2], lim[3]))))
                }
                "zlim" => Ok(lim_value(ax.zlim)),
                "clim" => Ok(lim_value(ax.clim)),
                "xtick" => {
                    if ax.xticks.is_some() {
                        Ok(ticks_value(ax.xticks.as_ref()))
                    } else {
                        let tb = tight_bounds(ax);
                        let lo = ax.xlim.map(|l| l.0).unwrap_or(tb[0]);
                        let hi = ax.xlim.map(|l| l.1).unwrap_or(tb[1]);
                        let vals = auto_ticks(lo, hi);
                        Ok(ticks_value(Some(&vals)))
                    }
                }
                "ytick" => {
                    if ax.yticks.is_some() {
                        Ok(ticks_value(ax.yticks.as_ref()))
                    } else {
                        let tb = tight_bounds(ax);
                        let lo = ax.ylim.map(|l| l.0).unwrap_or(tb[2]);
                        let hi = ax.ylim.map(|l| l.1).unwrap_or(tb[3]);
                        let vals = auto_ticks(lo, hi);
                        Ok(ticks_value(Some(&vals)))
                    }
                }
                "fontsize" => Ok(Value::scalar(ax.font_size.unwrap_or(10.0))),
                "position" => {
                    let p = ax.position.unwrap_or([0.13, 0.11, 0.775, 0.815]);
                    Ok(Value::Double(adytum_core::NumericArray::from_column_major(
                        adytum_core::Dims::matrix(1, 4),
                        vec![p[0], p[1], p[2], p[3]],
                    )))
                }
                "title" => Ok(text_handle_role(&ax.title, "Title")),
                "xlabel" => Ok(text_handle_role(&ax.xlabel, "XLabel")),
                "ylabel" => Ok(text_handle_role(&ax.ylabel, "YLabel")),
                "xgrid" => Ok(Value::Char(adytum_core::CharArray::row(if ax.grid {
                    "on"
                } else {
                    "off"
                }))),
                "ygrid" => Ok(Value::Char(adytum_core::CharArray::row(if ax.grid {
                    "on"
                } else {
                    "off"
                }))),
                "zlabel" => Ok(text_handle_role(&ax.zlabel, "ZLabel")),
                "xdir" => Ok(Value::Char(adytum_core::CharArray::row("x"))),
                "xscale" => Ok(Value::Char(adytum_core::CharArray::row(
                    ax.xscale.as_deref().unwrap_or("linear"),
                ))),
                "yscale" => Ok(Value::Char(adytum_core::CharArray::row(
                    ax.yscale.as_deref().unwrap_or("linear"),
                ))),
                "tag" => Ok(Value::Char(adytum_core::CharArray::row(&ax.tag))),
                "userdata" => Ok(ax.userdata.clone().unwrap_or_else(Value::empty_double)),
                "units" => Ok(Value::Char(adytum_core::CharArray::row(
                    ax.units.as_deref().unwrap_or("normalized"),
                ))),
                "nextplot" => Ok(Value::Char(adytum_core::CharArray::row(
                    ax.nextplot.as_deref().unwrap_or("replace"),
                ))),
                "color" => Ok(rgb_value_f64(ax.ax_color.unwrap_or([1.0, 1.0, 1.0]))),
                "dataaspectratio" => {
                    let d = ax.data_aspect.unwrap_or([1.0, 1.0, 1.0]);
                    Ok(Value::Double(adytum_core::NumericArray::from_column_major(
                        adytum_core::Dims::matrix(1, 3),
                        vec![d[0], d[1], d[2]],
                    )))
                }
                "xticklabel" => Ok(ax.xticklabel.clone().unwrap_or_else(Value::empty_double)),
                "yticklabel" => Ok(ax.yticklabel.clone().unwrap_or_else(Value::empty_double)),
                "visible" => Ok(Value::Char(adytum_core::CharArray::row(
                    if ax.visible_off { "off" } else { "on" },
                ))),
                "box" => Ok(Value::Char(adytum_core::CharArray::row(if ax.box_on {
                    "on"
                } else {
                    "off"
                }))),
                "children" => Ok(children_value(ax)),
                "type" => Ok(Value::Char(adytum_core::CharArray::row("axes"))),
                other => Err(rt_error(
                    "Adytum:InvalidProperty",
                    format!("get: unknown axes property '{other}'"),
                )),
            }
        }
        "line" => {
            let id = handle_id(&args[0]).unwrap_or(0.0) as usize;
            let ax = fig.cur_mut();
            let idx = if id == 0 {
                ax.lines.len().saturating_sub(1)
            } else {
                id - 1
            };
            let Some(line) = ax.lines.get(idx) else {
                // scatter stores markers in `points`; fall back to the last
                // points series so get(handle,'XData'/'YData'/'Color') works.
                let pt = ax.points.last();
                if let Some(l3) = ax.lines3d.last() {
                    let xs: Vec<f64> = l3.pts.iter().map(|p| p.0).collect();
                    let ys: Vec<f64> = l3.pts.iter().map(|p| p.1).collect();
                    let zs: Vec<f64> = l3.pts.iter().map(|p| p.2).collect();
                    return match prop.as_str() {
                        "xdata" => Ok(row_vec_value(&xs)),
                        "ydata" => Ok(row_vec_value(&ys)),
                        "zdata" => Ok(row_vec_value(&zs)),
                        "type" => Ok(Value::Char(adytum_core::CharArray::row("line"))),
                        _ => Err(rt_error(
                            "Adytum:InvalidProperty",
                            "get: invalid line handle",
                        )),
                    };
                }
                if let Some(pt) = pt {
                    let marker = match pt.marker {
                        Marker::None => "none",
                        Marker::Circle => "o",
                        Marker::Square => "s",
                        Marker::Diamond => "d",
                        Marker::Plus => "+",
                    };
                    return match prop.as_str() {
                        "color" => Ok(rgb_value(pt.color_rgb)),
                        "markersize" => Ok(Value::scalar(pt.marker_size)),
                        "marker" => Ok(Value::Char(adytum_core::CharArray::row(marker))),
                        "xdata" => Ok(row_vec_value(&pt.xs)),
                        "ydata" => Ok(row_vec_value(&pt.ys)),
                        "type" => Ok(Value::Char(adytum_core::CharArray::row("line"))),
                        _ => Err(rt_error(
                            "Adytum:InvalidProperty",
                            "get: invalid line handle",
                        )),
                    };
                }
                return Err(rt_error(
                    "Adytum:InvalidProperty",
                    "get: invalid line handle",
                ));
            };
            match prop.as_str() {
                "color" => Ok(match line.color_exact {
                    Some(c) => rgb_value_f64(c),
                    None => rgb_value(line.color_rgb),
                }),
                "linewidth" => Ok(Value::scalar(line.width)),
                "linestyle" => {
                    let text = match line.style {
                        LineStyle::Solid => "-",
                        LineStyle::Dashed => "--",
                        LineStyle::Dotted => ":",
                        LineStyle::DashDot => "-.",
                    };
                    Ok(Value::Char(adytum_core::CharArray::row(text)))
                }
                "marker" => {
                    let text = match line.marker {
                        Marker::None => "none",
                        Marker::Circle => "o",
                        Marker::Square => "s",
                        Marker::Diamond => "d",
                        Marker::Plus => "+",
                    };
                    Ok(Value::Char(adytum_core::CharArray::row(text)))
                }
                "markersize" => Ok(Value::scalar(line.marker_size)),
                "tag" => Ok(Value::Char(adytum_core::CharArray::row(&line.tag))),
                "displayname" => Ok(Value::Char(adytum_core::CharArray::row(&line.tag))),
                "visible" => Ok(Value::Char(adytum_core::CharArray::row("on"))),
                "parent" => Ok(Value::empty_double()),
                "userdata" => Ok(Value::empty_double()),
                "handlevisibility" => Ok(Value::Char(adytum_core::CharArray::row("on"))),
                "xdata" => Ok(row_vec_value(&line.xs)),
                "ydata" => Ok(row_vec_value(&line.ys)),
                "type" => Ok(Value::Char(adytum_core::CharArray::row("line"))),
                other => Err(rt_error(
                    "Adytum:InvalidProperty",
                    format!("get: unknown line property '{other}'"),
                )),
            }
        }
        "scatter" => {
            let id = handle_id(&args[0]).unwrap_or(0.0) as usize;
            let ax = fig.cur_mut();
            let idx = if id == 0 {
                ax.points.len().saturating_sub(1)
            } else {
                id - 1
            };
            let Some(p) = ax.points.get(idx) else {
                return Err(rt_error(
                    "Adytum:InvalidProperty",
                    "get: invalid scatter handle",
                ));
            };
            let marker = match p.marker {
                Marker::None => "none",
                Marker::Circle => "o",
                Marker::Square => "s",
                Marker::Diamond => "d",
                Marker::Plus => "+",
            };
            match prop.as_str() {
                "xdata" => Ok(row_vec_value(&p.xs)),
                "ydata" => Ok(row_vec_value(&p.ys)),
                "sizedata" => Ok(row_vec_value(&p.sizes())),
                "markersize" => Ok(Value::scalar(p.marker_size)),
                "marker" => Ok(Value::Char(adytum_core::CharArray::row(marker))),
                "color" => Ok(rgb_value(p.color_rgb)),
                "type" => Ok(Value::Char(adytum_core::CharArray::row("scatter"))),
                "visible" => Ok(Value::Char(adytum_core::CharArray::row("on"))),
                "parent" | "children" | "userdata" => Ok(Value::empty_double()),
                other => Err(rt_error(
                    "Adytum:InvalidProperty",
                    format!("get: unknown scatter property '{other}'"),
                )),
            }
        }
        "bar" => {
            let id = handle_id(&args[0]).unwrap_or(0.0) as usize;
            let ax = fig.cur_mut();
            let idx = if id == 0 {
                ax.bars.len().saturating_sub(1)
            } else {
                id - 1
            };
            let Some(b) = ax.bars.get(idx) else {
                return Err(rt_error(
                    "Adytum:InvalidProperty",
                    "get: invalid bar handle",
                ));
            };
            let tops: Vec<f64> = (0..b.xs.len()).map(|i| b.top_at(i)).collect();
            let c = palette_rgb(b.color);
            match prop.as_str() {
                "xdata" => Ok(row_vec_value(&b.xs)),
                "ydata" => Ok(row_vec_value(&tops)),
                "barwidth" => Ok(Value::scalar(b.bar_width())),
                "facecolor" => Ok(rgb_value(c)),
                "type" => Ok(Value::Char(adytum_core::CharArray::row("bar"))),
                "visible" => Ok(Value::Char(adytum_core::CharArray::row("on"))),
                "parent" | "children" | "userdata" => Ok(Value::empty_double()),
                other => Err(rt_error(
                    "Adytum:InvalidProperty",
                    format!("get: unknown bar property '{other}'"),
                )),
            }
        }
        "text" => {
            let ax = fig.cur_mut();
            if let Some(role) = text_handle_role_of(&args[0]) {
                let text = match role.as_str() {
                    "Title" => &ax.title,
                    "XLabel" => &ax.xlabel,
                    "YLabel" => &ax.ylabel,
                    "ZLabel" => &ax.zlabel,
                    _ => &ax.title,
                };
                let fs = match role.as_str() {
                    "Title" => ax.title_fs,
                    "XLabel" => ax.xlabel_fs,
                    "YLabel" => ax.ylabel_fs,
                    "ZLabel" => ax.zlabel_fs,
                    _ => None,
                };
                return match prop.as_str() {
                    "string" => Ok(Value::Char(adytum_core::CharArray::row(text))),
                    "fontsize" => Ok(Value::scalar(fs.unwrap_or(10.0))),
                    "type" => Ok(Value::Char(adytum_core::CharArray::row("text"))),
                    other => Err(rt_error(
                        "Adytum:InvalidProperty",
                        format!("get: unknown text property '{other}'"),
                    )),
                };
            }
            let id = handle_id(&args[0]).unwrap_or(0.0) as usize;
            let idx = if id == 0 {
                ax.texts.len().saturating_sub(1)
            } else {
                id - 1
            };
            let Some(t) = ax.texts.get(idx) else {
                return Err(rt_error(
                    "Adytum:InvalidProperty",
                    "get: invalid text handle",
                ));
            };
            match prop.as_str() {
                "string" => Ok(Value::Char(adytum_core::CharArray::row(&t.text))),
                "fontsize" => Ok(Value::scalar(t.size)),
                "color" => Ok(rgb_value(t.color)),
                "xdata" => Ok(Value::scalar(t.x)),
                "ydata" => Ok(Value::scalar(t.y)),
                "position" => Ok(Value::Double(adytum_core::NumericArray::from_column_major(
                    adytum_core::Dims::matrix(1, 2),
                    vec![t.x, t.y],
                ))),
                "type" => Ok(Value::Char(adytum_core::CharArray::row("text"))),
                other => Err(rt_error(
                    "Adytum:InvalidProperty",
                    format!("get: unknown text property '{other}'"),
                )),
            }
        }
        "surface" => {
            let ax = fig.cur_mut();
            match prop.as_str() {
                "cdata" => {
                    let Some(hm) = ax.heatmap.as_ref() else {
                        return Ok(Value::empty_double());
                    };
                    // Heatmap stores row-major; MATLAB CData is column-major.
                    let mut data = vec![0.0; hm.rows * hm.cols];
                    for r in 0..hm.rows {
                        for c in 0..hm.cols {
                            data[c * hm.rows + r] = hm.z[r * hm.cols + c];
                        }
                    }
                    Ok(Value::Double(adytum_core::NumericArray::from_column_major(
                        adytum_core::Dims::matrix(hm.rows, hm.cols),
                        data,
                    )))
                }
                "type" => Ok(Value::Char(adytum_core::CharArray::row("surface"))),
                other => Err(rt_error(
                    "Adytum:InvalidProperty",
                    format!("get: unknown surface property '{other}'"),
                )),
            }
        }
        "histogram" => match prop.as_str() {
            "counts" | "values" => {
                Ok(struct_slot_value(&args[0], "Counts").unwrap_or_else(|| row_vec_value(&[])))
            }
            "type" => Ok(Value::Char(adytum_core::CharArray::row("histogram"))),
            other => Err(rt_error(
                "Adytum:InvalidProperty",
                format!("get: unknown histogram property '{other}'"),
            )),
        },
        other => Err(rt_error(
            "Adytum:InvalidProperty",
            format!("get: unsupported object type '{other}'"),
        )),
    }
}

/// Builtin `findobj`: finds graphics objects matching property filters.
pub fn findobj(args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let mut fig_id = st.current;
    let mut start = 0usize;
    if let Some(first_arg) = args.first() {
        if let Some(id) = first_arg.as_f64() {
            if id >= 1.0 && id.fract() == 0.0 {
                fig_id = id as usize;
                start = 1;
            }
        } else if is_axes_handle(first_arg) {
            select_axes_from_handle(&mut st, first_arg);
            fig_id = st.current;
            start = 1;
        } else if matches!(first_arg, Value::Struct(_)) {
            start = 1;
        }
    }
    let mut want_type: Option<String> = None;
    let mut want_tag: Option<String> = None;
    let mut i = start;
    while i + 1 < args.len() {
        let key = text_of(&args[i]).to_ascii_lowercase();
        match key.as_str() {
            "type" => want_type = Some(text_of(&args[i + 1]).to_ascii_lowercase()),
            "tag" => want_tag = Some(text_of(&args[i + 1])),
            _ => {}
        }
        i += 2;
    }
    let Some((_, fig)) = st.figures.iter().find(|(id, _)| *id == fig_id) else {
        return Ok(Value::empty_double());
    };
    let mut data = Vec::new();
    let mut n = 0usize;
    let tag_ok = |tag: &str| match &want_tag {
        Some(w) => tag == w,
        None => true,
    };
    if want_tag.is_none() && (want_type.is_none() || want_type.as_deref() == Some("axes")) {
        for (ax_idx, _) in fig.axes.iter().enumerate() {
            data.push(Value::Char(adytum_core::CharArray::row("axes")));
            data.push(Value::scalar(
                (fig_id as f64) * 1000.0 + (ax_idx as f64) + 1.0,
            ));
            n += 1;
        }
    }
    for ax in &fig.axes {
        let mut push = |kind: &str, id: usize| {
            data.push(Value::Char(adytum_core::CharArray::row(kind)));
            data.push(Value::scalar(id as f64));
            n += 1;
        };
        if want_type.is_none() || want_type.as_deref() == Some("line") {
            for (idx, line) in ax.lines.iter().enumerate() {
                if tag_ok(&line.tag) {
                    push("line", idx + 1);
                }
            }
        }
        if want_type.is_none() || want_type.as_deref() == Some("scatter") {
            for idx in 0..ax.points.len() {
                if want_tag.is_none() {
                    push("scatter", idx + 1);
                }
            }
        }
        if want_type.is_none() || want_type.as_deref() == Some("bar") {
            for idx in 0..ax.bars.len() {
                if want_tag.is_none() {
                    push("bar", idx + 1);
                }
            }
        }
        if want_type.is_none() || want_type.as_deref() == Some("text") {
            for idx in 0..ax.texts.len() {
                if want_tag.is_none() {
                    push("text", idx + 1);
                }
            }
        }
    }
    Ok(Value::Struct(adytum_core::StructArray::from_column_major(
        adytum_core::Dims::matrix(n, 1),
        vec!["Type".to_string(), "Id".to_string()],
        data,
    )))
}

/// Builtin `gco`: returns the current axes object (same as `gca`).
pub fn gco(args: &[Value]) -> R {
    gca(args)
}

/// Builtin `zlim([zmin zmax])` or `z = zlim`: reads or sets z limits.
pub fn zlim(args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(arg) = args.first() {
        if text_of(arg).eq_ignore_ascii_case("auto") {
            if let Some(fig) = current_figure_mut(&mut st) {
                fig.cur_mut().zlim = None;
            }
            return Ok(Value::empty_double());
        }
        let (a, b) = parse_limits("zlim", "ZLim", arg)?;
        if let Some(fig) = current_figure_mut(&mut st) {
            fig.cur_mut().zlim = Some((a, b));
        }
        return Ok(Value::empty_double());
    }
    let z = current_figure_mut(&mut st).and_then(|f| f.cur_mut().zlim);
    Ok(lim_value(z))
}

/// Builtin `tiledlayout(m, n)`: starts a tiled axes layout.
pub fn tiledlayout(args: &[Value]) -> R {
    let m = args.first().and_then(Value::as_f64).unwrap_or(1.0).max(1.0) as usize;
    let n = args.get(1).and_then(Value::as_f64).unwrap_or(1.0).max(1.0) as usize;
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(fig) = current_figure_mut(&mut st) {
        if fig.layout != Some((m, n)) {
            let mut old = std::mem::take(&mut fig.axes);
            fig.axes = vec![Axes::default(); m * n];
            if !old.is_empty() {
                fig.axes[0] = old.remove(0);
            }
            fig.layout = Some((m, n));
        }
        fig.next_idx = 0;
        fig.current = 0;
    }
    let fig_id = st.current;
    Ok(graphics_handle_id(
        "tiledlayout",
        (fig_id as f64) * 1000.0 + 999.0,
    ))
}

/// Builtin `nexttile` / `nexttile(k)`: selects the next tiled axes.
pub fn nexttile(args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(fig) = current_figure_mut(&mut st) {
        let (m, n) = fig.layout.unwrap_or((1, 1));
        let total = (m * n).max(1);
        let k = match args.first().and_then(Value::as_f64) {
            Some(k) => k.max(1.0) as usize,
            None => fig.next_idx + 1,
        };
        if k > total {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "nexttile: index exceeds the tiled layout",
            ));
        }
        if fig.axes.len() < total {
            fig.axes.resize_with(total, Axes::default);
        }
        fig.next_idx = k;
        fig.current = k - 1;
    }
    let fig_id = st.current;
    let ax_id = current_figure_mut(&mut st).map(|f| f.current).unwrap_or(0);
    Ok(axes_handle_value(fig_id, ax_id))
}

/// Builtin `heatmap(x, y, Z)`: heatmap with labelled x/y (imagesc pipeline).
pub fn heatmap(args: &[Value]) -> R {
    imagesc_impl("heatmap", args)
}

fn fill_impl(who: &str, args: &[Value]) -> R {
    if args.len() < 2 {
        return Err(rt_error(
            "Adytum:InvalidCall",
            format!("{who}: expected (x, y, color)"),
        ));
    }
    let xs = real_vec(&args[0])?;
    let ys = real_vec(&args[1])?;
    if xs.len() != ys.len() {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            format!("{who}: x and y must have the same number of elements"),
        ));
    }
    if xs.is_empty() {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            format!("{who}: polygon must have at least one vertex"),
        ));
    }
    let mut face: Option<[u8; 3]> = None;
    let mut edge: Option<[u8; 3]> = Some([0, 0, 0]);
    let mut face_set = false;
    let mut i = 2usize;
    while i < args.len() {
        let key = text_of(&args[i]).to_ascii_lowercase();
        if (key == "facecolor" || key == "edgecolor") && i + 1 < args.len() {
            let val = &args[i + 1];
            let txt = text_of(val).to_ascii_lowercase();
            let col = if txt == "none" {
                None
            } else {
                Some(parse_colorish(val).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidArgument",
                        format!("{who}: invalid {key} value"),
                    )
                })?)
            };
            if key == "facecolor" {
                face = col;
                face_set = true;
            } else {
                edge = col;
            }
            i += 2;
            continue;
        }
        if !face_set {
            if let Some(col) = parse_colorish(&args[i]) {
                face = Some(col);
                face_set = true;
                i += 1;
                continue;
            }
        }
        return Err(rt_error(
            "Adytum:InvalidProperty",
            format!("{who}: unknown argument '{}'", text_of(&args[i])),
        ));
    }
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let hold = current_figure_mut(&mut st).map(|f| f.hold).unwrap_or(false);
    if let Some(fig) = current_figure_mut(&mut st) {
        let axes = fig.cur_mut();
        if !hold {
            axes.clear_series();
        }
        axes.polygons.push(PolyShape { xs, ys, face, edge });
    }
    Ok(graphics_handle("patch"))
}

/// Builtin `fill(x, y, color, ...)`: appends a filled polygon.
pub fn fill(args: &[Value]) -> R {
    fill_impl("fill", args)
}

/// Builtin `patch(x, y, color, ...)`: same polygon representation as `fill`.
pub fn patch(args: &[Value]) -> R {
    fill_impl("patch", args)
}

/// Builtin `quiver3(X, Y, Z, U, V, W)`: 3D vector segments drawn through the
/// existing 3D projection.
pub fn quiver3(args: &[Value]) -> R {
    if args.len() < 6 {
        return Err(rt_error(
            "Adytum:InvalidCall",
            "quiver3: expected (X, Y, Z, U, V, W)",
        ));
    }
    let xs = real_vec(&args[0])?;
    let ys = real_vec(&args[1])?;
    let zs = real_vec(&args[2])?;
    let us = real_vec(&args[3])?;
    let vs = real_vec(&args[4])?;
    let ws = real_vec(&args[5])?;
    let n = xs.len();
    for (name, v) in [("Y", &ys), ("Z", &zs), ("U", &us), ("V", &vs), ("W", &ws)] {
        if v.len() != n {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                format!("quiver3: {name} must have the same number of elements as X"),
            ));
        }
    }
    if n > 4000 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "quiver3: too many vectors (limit 4000)",
        ));
    }
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let hold = current_figure_mut(&mut st).map(|f| f.hold).unwrap_or(false);
    if let Some(fig) = current_figure_mut(&mut st) {
        let axes = fig.cur_mut();
        if !hold {
            axes.clear_series();
        }
        let base = axes.lines3d.len();
        for k in 0..n {
            let (x, y, z) = (xs[k], ys[k], zs[k]);
            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                continue;
            }
            let end = (x + us[k], y + vs[k], z + ws[k]);
            axes.lines3d.push(Line3 {
                pts: vec![(x, y, z), end],
                color: (base + k) % PALETTE.len(),
            });
        }
    }
    Ok(Value::empty_double())
}

/// Evaluates the classic `peaks` test surface at (x, y).
fn peaks_value(x: f64, y: f64) -> f64 {
    3.0 * (1.0 - x).powi(2) * (-(x * x) - (y + 1.0).powi(2)).exp()
        - 10.0 * (x / 5.0 - x.powi(3) - y.powi(5)) * (-(x * x) - y * y).exp()
        - (1.0 / 3.0) * (-(x + 1.0).powi(2) - y * y).exp()
}

/// Builtin `peaks` / `peaks(n)`: analytic test matrix (default 49x49 on
/// x, y = -3:0.125:3). Column c varies x, row r varies y (meshgrid layout).
pub fn peaks(args: &[Value]) -> R {
    let n = match args.first().and_then(Value::as_f64) {
        Some(v) if v >= 2.0 => v.floor() as usize,
        _ => 49,
    };
    if n > 400 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "peaks: n is too large (limit 400)",
        ));
    }
    let mut grid = Vec::with_capacity(n);
    for k in 0..n {
        grid.push(-3.0 + 6.0 * k as f64 / (n - 1) as f64);
    }
    let mut data = vec![0.0; n * n];
    for r in 0..n {
        for c in 0..n {
            data[r + c * n] = peaks_value(grid[c], grid[r]);
        }
    }
    Ok(Value::Double(adytum_core::NumericArray::from_column_major(
        adytum_core::Dims::matrix(n, n),
        data,
    )))
}

/// Builtin `sphere(n)` / `sphere`: returns `[X, Y, Z]` (n+1)x(n+1) grids.
pub fn sphere(args: &[Value], nout: usize) -> Result<Vec<Value>, AdytumError> {
    let n = args
        .first()
        .and_then(Value::as_f64)
        .filter(|v| *v >= 2.0)
        .map(|v| v.floor() as usize)
        .unwrap_or(20);
    if n > 400 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "sphere: n is too large (limit 400)",
        ));
    }
    let m = n + 1;
    let (mut xs, mut ys, mut zs) = (vec![0.0; m * m], vec![0.0; m * m], vec![0.0; m * m]);
    for r in 0..m {
        let phi = std::f64::consts::PI * r as f64 / n as f64;
        for c in 0..m {
            let theta = 2.0 * std::f64::consts::PI * c as f64 / n as f64;
            let idx = r + c * m;
            xs[idx] = phi.sin() * theta.cos();
            ys[idx] = phi.sin() * theta.sin();
            zs[idx] = phi.cos();
        }
    }
    let mk = |d: Vec<f64>| {
        Value::Double(adytum_core::NumericArray::from_column_major(
            adytum_core::Dims::matrix(m, m),
            d,
        ))
    };
    let vals = vec![mk(xs), mk(ys), mk(zs)];
    let take = nout.clamp(1, 3);
    Ok(vals.into_iter().take(take).collect())
}

/// Builtin `cylinder(r, n)`: returns `[X, Y, Z]` (rows = 2 for scalar r, or
/// numel(r) for a radius profile; cols = n+1).
pub fn cylinder(args: &[Value], nout: usize) -> Result<Vec<Value>, AdytumError> {
    let r = match args.first() {
        Some(v) => real_vec(v)?,
        None => vec![1.0],
    };
    if r.is_empty() {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "cylinder: radius profile must not be empty",
        ));
    }
    let n = args
        .get(1)
        .and_then(Value::as_f64)
        .filter(|v| *v >= 1.0)
        .map(|v| v.floor() as usize)
        .unwrap_or(20);
    if n > 400 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "cylinder: n is too large (limit 400)",
        ));
    }
    let radii: Vec<f64> = if r.len() == 1 { vec![r[0], r[0]] } else { r };
    let rows = radii.len();
    let cols = n + 1;
    let mut xs = vec![0.0; rows * cols];
    let mut ys = vec![0.0; rows * cols];
    let mut zs = vec![0.0; rows * cols];
    for (i, &rad) in radii.iter().enumerate() {
        let z = if rows > 1 {
            i as f64 / (rows - 1) as f64
        } else {
            0.0
        };
        for c in 0..cols {
            let theta = 2.0 * std::f64::consts::PI * c as f64 / n as f64;
            let idx = i + c * rows;
            xs[idx] = rad * theta.cos();
            ys[idx] = rad * theta.sin();
            zs[idx] = z;
        }
    }
    let mk = |d: Vec<f64>| {
        Value::Double(adytum_core::NumericArray::from_column_major(
            adytum_core::Dims::matrix(rows, cols),
            d,
        ))
    };
    let vals = vec![mk(xs), mk(ys), mk(zs)];
    let take = nout.clamp(1, 3);
    Ok(vals.into_iter().take(take).collect())
}

/// Builtin `plotmatrix(X)`: n-by-n scatter matrix (one axes per column pair).
pub fn plotmatrix(args: &[Value]) -> R {
    let (data, rows, cols) = matrix_row_major(first(args)?, "plotmatrix")?;
    if cols == 0 || rows == 0 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "plotmatrix: matrix must not be empty",
        ));
    }
    if cols > 12 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "plotmatrix: too many columns (limit 12)",
        ));
    }
    let n = cols;
    {
        let mut st = state().lock().unwrap();
        ensure_figure(&mut st);
        if let Some(fig) = current_figure_mut(&mut st) {
            fig.axes = vec![Axes::default(); n * n];
            fig.layout = Some((n, n));
            fig.current = 0;
        }
    }
    let col_vec = |which: usize| -> Value {
        let mut v = Vec::with_capacity(rows);
        for r in 0..rows {
            v.push(data[r * cols + which]);
        }
        Value::Double(adytum_core::NumericArray::from_column_major(
            adytum_core::Dims::matrix(1, rows),
            v,
        ))
    };
    for i in 0..n {
        for j in 0..n {
            {
                let mut st = state().lock().unwrap();
                if let Some(fig) = current_figure_mut(&mut st) {
                    fig.current = i * n + j;
                }
            }
            let x = col_vec(j);
            let y = col_vec(i);
            scatter(&[x, y])?;
        }
    }
    // MATLAB returns the p-by-p matrix of axes handles.
    let fig_id = {
        let st = state().lock().unwrap();
        st.current
    };
    let mut data = Vec::with_capacity(n * n * 2);
    for j in 0..n {
        for i in 0..n {
            data.push(Value::Char(adytum_core::CharArray::row("axes")));
            data.push(Value::scalar(
                (fig_id as f64) * 1000.0 + ((i * n + j) as f64) + 1.0,
            ));
        }
    }
    Ok(Value::Struct(adytum_core::StructArray::from_column_major(
        adytum_core::Dims::matrix(n, n),
        vec!["Type".to_string(), "Id".to_string()],
        data,
    )))
}

/// Builtin `shading` / `lighting` / `view`: accepted for compatibility (3D
/// surface shading/lighting/camera settings are stored as no-ops).
pub fn noop_3d(_args: &[Value]) -> R {
    Ok(Value::empty_double())
}

/// Builtin `scatter`: adds a scatter point series.
/// Supports `scatter(x,y)`, `scatter(x,y,S)` and `scatter(...,'filled', Name, Value)`.
pub fn scatter(args: &[Value]) -> R {
    let nv_start = args
        .iter()
        .position(|v| matches!(v, Value::Char(_) | Value::String(_)))
        .unwrap_or(args.len());
    let pos = &args[..nv_start];
    let (xs, ys) = match pos.len() {
        0 => {
            return Err(rt_error(
                "Adytum:InvalidCall",
                "scatter: not enough input arguments",
            ));
        }
        1 => {
            let ys = real_vec(&pos[0])?;
            let xs = (1..=ys.len()).map(|i| i as f64).collect();
            (xs, ys)
        }
        _ => {
            let xs = real_vec(&pos[0])?;
            let ys = real_vec(&pos[1])?;
            (xs, ys)
        }
    };
    if xs.len() != ys.len() {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "scatter: x and y must have the same number of elements",
        ));
    }
    let mut size_data: Vec<f64> = Vec::new();
    if let Some(s) = pos.get(2) {
        let values = vector_f64(s).ok_or_else(|| {
            rt_error(
                "Adytum:InvalidArgument",
                "scatter: SizeData must be numeric",
            )
        })?;
        if values.is_empty() {
            // [] keeps the default marker size.
        } else if values.len() == 1 {
            size_data = vec![values[0]; xs.len()];
        } else if values.len() == xs.len() {
            size_data = values;
        } else {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "scatter: SizeData must be a scalar or match the number of points",
            ));
        }
    }
    let mut tail = Vec::new();
    let mut i = nv_start;
    while i < args.len() {
        if matches!(&args[i], Value::Char(_) | Value::String(_))
            && text_of(&args[i]).eq_ignore_ascii_case("filled")
            && (i + 1 == args.len() || matches!(&args[i + 1], Value::Char(_) | Value::String(_)))
        {
            i += 1;
            continue;
        }
        tail.push(args[i].clone());
        i += 1;
    }
    let pairs = collect_nv("scatter", &tail, 0)?;
    let mut marker_size = 6.0f64;
    for (key, val) in pairs {
        match key.as_str() {
            "sizedata" => {
                let values = vector_f64(&val).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidArgument",
                        "scatter: SizeData must be numeric",
                    )
                })?;
                if values.is_empty() {
                    size_data.clear();
                } else if values.len() == 1 {
                    size_data = vec![values[0]; xs.len()];
                } else if values.len() == xs.len() {
                    size_data = values;
                } else {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "scatter: SizeData must be a scalar or match the number of points",
                    ));
                }
            }
            "markersize" => {
                marker_size = val.as_f64().filter(|m| *m > 0.0).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidArgument",
                        "scatter: MarkerSize must be positive",
                    )
                })?;
            }
            "marker" | "color" | "markerfacecolor" | "markeredgecolor" | "linewidth" | "tag"
            | "displayname" => {}
            other => {
                return Err(rt_error(
                    "Adytum:InvalidProperty",
                    format!("scatter: unknown property '{other}'"),
                ));
            }
        }
    }
    if !size_data.is_empty() {
        marker_size = size_data[0];
    }
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let hold = current_figure_mut(&mut st).map(|f| f.hold).unwrap_or(false);
    let mut id = 1.0;
    if let Some(fig) = current_figure_mut(&mut st) {
        let axes = fig.cur_mut();
        if !hold {
            axes.clear_series();
        }
        let color = (axes.lines.len() + axes.points.len() + axes.bars.len()) % PALETTE.len();
        let mut pt = Points::new(xs, ys, color);
        pt.marker_size = marker_size;
        pt.size_data = size_data;
        axes.points.push(pt);
        id = axes.points.len() as f64;
    }
    Ok(graphics_handle_id("scatter", id))
}

/// Builtin `bar`: vertical bar chart (`bar(y)`, `bar(x, y)` or `bar(Y, 'stacked')`).
pub fn bar(args: &[Value]) -> R {
    if args.is_empty() {
        return Err(rt_error(
            "Adytum:InvalidCall",
            "bar: not enough input arguments",
        ));
    }
    let style = match args.last() {
        Some(v) if matches!(v, Value::Char(_) | Value::String(_)) => {
            match text_of(v).to_ascii_lowercase().as_str() {
                "stacked" => "stacked",
                "grouped" => "grouped",
                "hist" => "hist",
                _ => "",
            }
        }
        _ => "",
    };
    let pos = if style.is_empty() {
        args
    } else {
        &args[..args.len() - 1]
    };
    if pos.is_empty() {
        return Err(rt_error(
            "Adytum:InvalidCall",
            "bar: not enough input arguments",
        ));
    }
    // Matrix Y: rows are x groups, columns are bar series.
    let (xs, is_matrix) = if pos.len() == 1 {
        let dims = pos[0].dims();
        if dims.rows() > 1 && dims.cols() > 1 {
            let (_, rows, _cols) = matrix_row_major(&pos[0], "bar")?;
            let xs = (1..=rows).map(|i| i as f64).collect();
            (xs, true)
        } else {
            let ys = real_vec(&pos[0])?;
            let xs = (1..=ys.len()).map(|i| i as f64).collect();
            (xs, false)
        }
    } else {
        let xs = real_vec(&pos[0])?;
        let dims = pos[1].dims();
        if dims.rows() > 1 && dims.cols() > 1 {
            let (_, rows, _cols) = matrix_row_major(&pos[1], "bar")?;
            if !xs.is_empty() && xs.len() != rows {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    "bar: x and y must have the same number of elements",
                ));
            }
            let xs = if xs.is_empty() {
                (1..=rows).map(|i| i as f64).collect()
            } else {
                xs
            };
            (xs, true)
        } else {
            let _ys = real_vec(&pos[1])?;
            (xs, false)
        }
    };
    if is_matrix {
        let (z, rows, cols) = matrix_row_major(&pos[pos.len() - 1], "bar")?;
        if xs.len() != rows {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "bar: x and y must have the same number of elements",
            ));
        }
        let stacked = style == "stacked";
        let step = if xs.len() >= 2 {
            let lo = xs.iter().cloned().fold(f64::INFINITY, f64::min);
            let hi = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            (hi - lo) / (xs.len() - 1) as f64
        } else {
            1.0
        };
        let width = if stacked {
            0.8
        } else {
            0.8 / cols.max(1) as f64
        } * step;
        let mut st = state().lock().unwrap();
        ensure_figure(&mut st);
        let hold = current_figure_mut(&mut st).map(|f| f.hold).unwrap_or(false);
        let mut last_id = 1.0;
        if let Some(fig) = current_figure_mut(&mut st) {
            let axes = fig.cur_mut();
            if !hold {
                axes.clear_series();
            }
            let base = axes.lines.len() + axes.points.len() + axes.bars.len();
            for c in 0..cols {
                let mut heights = Vec::with_capacity(rows);
                let mut bottoms = Vec::with_capacity(rows);
                for r in 0..rows {
                    heights.push(z[r * cols + c]);
                    let b = if stacked {
                        (0..c).map(|k| z[r * cols + k]).sum()
                    } else {
                        0.0
                    };
                    bottoms.push(b);
                }
                let x_shift = if stacked {
                    0.0
                } else {
                    (c as f64 - (cols - 1) as f64 / 2.0) * step / cols.max(1) as f64
                };
                let xs_c: Vec<f64> = xs.iter().map(|&x| x + x_shift).collect();
                axes.bars.push(Bars {
                    xs: xs_c,
                    heights,
                    color: (base + c) % PALETTE.len(),
                    bottoms,
                    width: Some(width),
                });
                last_id = axes.bars.len() as f64;
            }
        }
        return Ok(graphics_handle_id("bar", last_id));
    }
    let ys = if pos.len() == 1 {
        real_vec(&pos[0])?
    } else {
        real_vec(&pos[1])?
    };
    if xs.len() != ys.len() {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "bar: x and y must have the same number of elements",
        ));
    }
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let hold = current_figure_mut(&mut st).map(|f| f.hold).unwrap_or(false);
    if let Some(fig) = current_figure_mut(&mut st) {
        let axes = fig.cur_mut();
        if !hold {
            axes.clear_series();
        }
        let color = (axes.lines.len() + axes.points.len() + axes.bars.len()) % PALETTE.len();
        axes.bars.push(Bars {
            xs,
            heights: ys,
            color,
            bottoms: Vec::new(),
            width: None,
        });
    }
    Ok(graphics_handle("bar"))
}

/// Builtin `hist`: histogram bar chart (`hist(y)` or `hist(y, nbins)`).
pub fn hist(args: &[Value]) -> R {
    let data = real_vec(first(args)?)?;
    let nbins = match args.get(1) {
        Some(v) => v.as_f64().unwrap_or(10.0).max(1.0) as usize,
        None => 10,
    };
    if data.is_empty() {
        return Ok(graphics_handle("bar"));
    }
    let mut mn = f64::INFINITY;
    let mut mx = f64::NEG_INFINITY;
    for &x in &data {
        if x.is_finite() {
            mn = mn.min(x);
            mx = mx.max(x);
        }
    }
    if !mn.is_finite() {
        return Ok(graphics_handle("bar"));
    }
    if mn == mx {
        mn -= 0.5;
        mx += 0.5;
    }
    let width = (mx - mn) / nbins as f64;
    let mut counts = vec![0.0f64; nbins];
    for &x in &data {
        if !x.is_finite() {
            continue;
        }
        let mut idx = ((x - mn) / width).floor() as isize;
        if idx < 0 {
            idx = 0;
        }
        if idx >= nbins as isize {
            idx = nbins as isize - 1;
        }
        counts[idx as usize] += 1.0;
    }
    let centers: Vec<f64> = (0..nbins).map(|i| mn + (i as f64 + 0.5) * width).collect();
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let hold = current_figure_mut(&mut st).map(|f| f.hold).unwrap_or(false);
    if let Some(fig) = current_figure_mut(&mut st) {
        let axes = fig.cur_mut();
        if !hold {
            axes.clear_series();
        }
        let color = (axes.lines.len() + axes.points.len() + axes.bars.len()) % PALETTE.len();
        axes.bars.push(Bars {
            xs: centers,
            heights: counts,
            color,
            bottoms: Vec::new(),
            width: None,
        });
    }
    Ok(graphics_handle("bar"))
}

/// Builtin `plot3(x, y, z)`: a 3D polyline drawn via axonometric projection.
pub fn plot3(args: &[Value]) -> R {
    if args.len() < 3 {
        return Err(rt_error("Adytum:InvalidCall", "plot3: expected (x, y, z)"));
    }
    let xs = real_vec(&args[0])?;
    let ys = real_vec(&args[1])?;
    let zs = real_vec(&args[2])?;
    if xs.len() != ys.len() || xs.len() != zs.len() {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "plot3: x, y and z must have the same number of elements",
        ));
    }
    let pts: Vec<(f64, f64, f64)> = xs
        .into_iter()
        .zip(ys)
        .zip(zs)
        .map(|((x, y), z)| (x, y, z))
        .collect();
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let hold = current_figure_mut(&mut st).map(|f| f.hold).unwrap_or(false);
    if let Some(fig) = current_figure_mut(&mut st) {
        let axes = fig.cur_mut();
        if !hold {
            axes.clear_series();
        }
        let color = (axes.lines.len() + axes.points.len() + axes.bars.len() + axes.lines3d.len())
            % PALETTE.len();
        axes.lines3d.push(Line3 { pts, color });
    }
    let id = current_figure_mut(&mut st)
        .map(|f| f.cur_mut().lines3d.len() as f64)
        .unwrap_or(1.0);
    Ok(graphics_handle_id("line", id))
}

/// Builds grid wireframe lines for a matrix `z` (row/col indices as x/y).
fn surface_lines(z: &Value) -> Result<Vec<Line3>, AdytumError> {
    let dims = z.dims();
    let data = real_vec(z)?;
    let (nrows, ncols) = (dims.rows(), dims.cols());
    let mut lines: Vec<Line3> = Vec::new();
    let color = 0;
    for r in 0..nrows {
        let pts: Vec<(f64, f64, f64)> = (0..ncols)
            .map(|c| (c as f64 + 1.0, r as f64 + 1.0, data[c * nrows + r]))
            .collect();
        lines.push(Line3 { pts, color });
    }
    for c in 0..ncols {
        let pts: Vec<(f64, f64, f64)> = (0..nrows)
            .map(|r| (c as f64 + 1.0, r as f64 + 1.0, data[c * nrows + r]))
            .collect();
        lines.push(Line3 { pts, color });
    }
    Ok(lines)
}

/// Builtin `surf(z)` / `mesh(z)`: wireframe surface plot.
pub fn surf(args: &[Value]) -> R {
    let z = first(args)?;
    let lines = surface_lines(z)?;
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let hold = current_figure_mut(&mut st).map(|f| f.hold).unwrap_or(false);
    if let Some(fig) = current_figure_mut(&mut st) {
        let axes = fig.cur_mut();
        if !hold {
            axes.clear_series();
        }
        let base = (axes.lines.len() + axes.points.len() + axes.bars.len() + axes.lines3d.len())
            % PALETTE.len();
        for (i, mut l) in lines.into_iter().enumerate() {
            l.color = (base + i) % PALETTE.len();
            axes.lines3d.push(l);
        }
    }
    Ok(graphics_handle("surface"))
}

/// Builtin `mesh(z)`: alias of `surf` wireframe surface.
pub fn mesh(args: &[Value]) -> R {
    surf(args)
}

/// Builtin `close(...)`: close figures (`close all`, `close`, `close(h)`).
pub fn close(args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    let all = args
        .iter()
        .any(|v| matches!(v, Value::Char(c) if c.as_string().eq_ignore_ascii_case("all")));
    if all || args.is_empty() {
        st.figures.clear();
        st.current = 0;
        return Ok(Value::empty_double());
    }
    if let Some(id) = args.first().and_then(|v| v.as_f64()) {
        let id = id as usize;
        st.figures.retain(|(i, _)| *i != id);
    }
    Ok(Value::empty_double())
}

/// Builtin `drawnow`: no-op (headless rendering; no interactive window).
pub fn drawnow(_args: &[Value]) -> R {
    Ok(Value::empty_double())
}

/// Builtin `contour3(Z)`: 3D contour wireframe (alias of `surf`).
pub fn contour3(args: &[Value]) -> R {
    surf(args)
}

/// Builtin `quiver(x, y)`: vector-field sketch (drawn as line through points).
pub fn quiver(args: &[Value]) -> R {
    plot(args)
}

/// Builtin `scatter3(x, y, z)`: 3D scatter (drawn via `plot3`).
pub fn scatter3(args: &[Value]) -> R {
    plot3(args)
}

/// Builtin `slice(Z)`: slice plot (wireframe via `surf`).
pub fn slice(args: &[Value]) -> R {
    surf(args)
}

/// Builtin `surf3(Z)`: alias of `surf`.
pub fn surf3(args: &[Value]) -> R {
    surf(args)
}

/// Builtin `histogram(y)`: histogram bars (alias of `hist`).
pub fn histogram(args: &[Value]) -> R {
    let data = real_vec(first(args)?)?;
    let nbins_arg = args
        .get(1)
        .and_then(Value::as_f64)
        .map(|x| x.max(1.0) as usize);
    let finite: Vec<f64> = data.iter().copied().filter(|x| x.is_finite()).collect();
    if finite.is_empty() {
        return Ok(Value::Struct(adytum_core::StructArray::from_column_major(
            adytum_core::Dims::scalar(),
            vec!["Type".into(), "Counts".into()],
            vec![
                Value::Char(adytum_core::CharArray::row("histogram")),
                row_vec_value(&[]),
            ],
        )));
    }
    let (centers, counts): (Vec<f64>, Vec<f64>) = if let Some(nbins) = nbins_arg {
        let mut mn = f64::INFINITY;
        let mut mx = f64::NEG_INFINITY;
        for &x in &finite {
            mn = mn.min(x);
            mx = mx.max(x);
        }
        if mn == mx {
            mn -= 0.5;
            mx += 0.5;
        }
        let width = (mx - mn) / nbins as f64;
        let mut counts = vec![0.0f64; nbins];
        for &x in &finite {
            let mut idx = ((x - mn) / width).floor() as isize;
            if idx < 0 {
                idx = 0;
            }
            if idx >= nbins as isize {
                idx = nbins as isize - 1;
            }
            counts[idx as usize] += 1.0;
        }
        let centers: Vec<f64> = (0..nbins).map(|i| mn + (i as f64 + 0.5) * width).collect();
        (centers, counts)
    } else {
        let mut mn = f64::INFINITY;
        let mut mx = f64::NEG_INFINITY;
        for &x in &finite {
            mn = mn.min(x);
            mx = mx.max(x);
        }
        let all_int = finite.iter().all(|x| (x - x.round()).abs() < 1e-12);
        if all_int && (mx - mn) <= 100.0 {
            let lo = mn.round() as i64;
            let hi = mx.round() as i64;
            let n = (hi - lo + 1).max(1) as usize;
            let centers: Vec<f64> = (0..n).map(|i| lo as f64 + i as f64).collect();
            let mut counts = vec![0.0f64; n];
            for &x in &finite {
                let idx = (x.round() as i64 - lo).clamp(0, n as i64 - 1) as usize;
                counts[idx] += 1.0;
            }
            (centers, counts)
        } else {
            let nbins = 10usize;
            if mn == mx {
                mn -= 0.5;
                mx += 0.5;
            }
            let width = (mx - mn) / nbins as f64;
            let mut counts = vec![0.0f64; nbins];
            for &x in &finite {
                let mut idx = ((x - mn) / width).floor() as isize;
                if idx < 0 {
                    idx = 0;
                }
                if idx >= nbins as isize {
                    idx = nbins as isize - 1;
                }
                counts[idx as usize] += 1.0;
            }
            let centers: Vec<f64> = (0..nbins).map(|i| mn + (i as f64 + 0.5) * width).collect();
            (centers, counts)
        }
    };
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let hold = current_figure_mut(&mut st).map(|f| f.hold).unwrap_or(false);
    let mut id = 1.0;
    if let Some(fig) = current_figure_mut(&mut st) {
        let axes = fig.cur_mut();
        if !hold {
            axes.clear_series();
        }
        let color = (axes.lines.len() + axes.points.len() + axes.bars.len()) % PALETTE.len();
        axes.bars.push(Bars {
            xs: centers.clone(),
            heights: counts.clone(),
            color,
            bottoms: Vec::new(),
            width: None,
        });
        id = axes.bars.len() as f64;
    }
    Ok(Value::Struct(adytum_core::StructArray::from_column_major(
        adytum_core::Dims::scalar(),
        vec![
            "Type".into(),
            "Id".into(),
            "Counts".into(),
            "Centers".into(),
        ],
        vec![
            Value::Char(adytum_core::CharArray::row("histogram")),
            Value::scalar(id),
            row_vec_value(&counts),
            row_vec_value(&centers),
        ],
    )))
}

/// Builtin `histogram2(Z)`: 2D histogram (wireframe via `surf`).
pub fn histogram2(args: &[Value]) -> R {
    surf(args)
}

/// Builtin `boxplot(y)`: box-style summary drawn as bars (median ± quartiles).
pub fn boxplot(args: &[Value]) -> R {
    let y = real_vec(first(args)?)?;
    if y.is_empty() {
        return Ok(Value::empty_double());
    }
    let mut sorted = y.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = sorted.len();
    let q = |p: f64| -> f64 {
        let idx = ((n - 1) as f64 * p).round() as usize;
        sorted[idx.min(n - 1)]
    };
    let bars = Value::Double(adytum_core::NumericArray::from_column_major(
        adytum_core::Dims::matrix(1, 3),
        vec![q(0.25), q(0.5), q(0.75)],
    ));
    bar(&[bars])
}

/// Builtin `surfc(Z)`: surface-style alias of `surf`.
pub fn surfc(args: &[Value]) -> R {
    surf(args)
}
/// Builtin `meshc(Z)`: mesh-style alias of `surf`.
pub fn meshc(args: &[Value]) -> R {
    surf(args)
}
/// Builtin `waterfall(Z)`: waterfall sketch (alias of `surf`).
pub fn waterfall(args: &[Value]) -> R {
    surf(args)
}
/// Builtin `ribbon(Z)`: ribbon sketch (alias of `surf`).
pub fn ribbon(args: &[Value]) -> R {
    surf(args)
}
/// Builtin `trisurf(Z)`: triangle surface (alias of `surf`).
pub fn trisurf(args: &[Value]) -> R {
    surf(args)
}
/// Builtin `bar3(Z)`: 3-D bar sketch (alias of `bar`).
pub fn bar3(args: &[Value]) -> R {
    bar(args)
}
/// Builtin `hist3(Z)`: histogram sketch (alias of `hist`).
pub fn hist3(args: &[Value]) -> R {
    hist(args)
}
/// Builtin `stem3(x,y,z)`: stem plot (alias of `plot3`).
pub fn stem3(args: &[Value]) -> R {
    plot3(args)
}
/// Builtin `compass(U)`: vector sketch (alias of `plot`).
pub fn compass(args: &[Value]) -> R {
    plot(args)
}
/// Builtin `feather(U)`: vector sketch (alias of `plot`).
pub fn feather(args: &[Value]) -> R {
    plot(args)
}
/// Builtin `polarplot(theta, rho)`: polar sketch (alias of `plot`).
pub fn polarplot(args: &[Value]) -> R {
    plot(args)
}
/// Builtin `pie(v)`: bar-style sketch of shares.
pub fn pie(args: &[Value]) -> R {
    bar(args)
}
/// Builtin `pie3(v)`: bar-style sketch of shares (3-D alias).
pub fn pie3(args: &[Value]) -> R {
    bar(args)
}

/// Builtin `sgtitle(text)`: figure-level title drawn at the top.
pub fn sgtitle(args: &[Value]) -> R {
    let text = first(args).map(text_of).unwrap_or_default();
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(fig) = current_figure_mut(&mut st) {
        fig.sgtitle = text;
    }
    Ok(Value::empty_double())
}

/// Builtin `gca`: returns a minimal axes handle struct describing the
/// current axes (Type/Title/XLabel/YLabel/Children/XLim/YLim).
pub fn gca(_args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let fig_id = st.current;
    let (title, xlabel, ylabel, children, xlim, ylim, zlim, clim, ax_id) = {
        let Some(fig) = current_figure_mut(&mut st) else {
            return Ok(Value::empty_double());
        };
        let ax_index = fig.current;
        let ax = fig.cur_mut();
        let children = ax.lines.len() + ax.points.len() + ax.bars.len() + ax.lines3d.len();
        let tb = tight_bounds(ax);
        (
            ax.title.clone(),
            ax.xlabel.clone(),
            ax.ylabel.clone(),
            children,
            Some((tb[0], tb[1])),
            Some((tb[2], tb[3])),
            ax.zlim,
            ax.clim,
            ax_index,
        )
    };
    let lim = |v: Option<(f64, f64)>| -> Value {
        match v {
            Some((a, b)) => Value::Double(adytum_core::NumericArray::from_column_major(
                adytum_core::Dims::matrix(1, 2),
                vec![a, b],
            )),
            None => Value::Double(adytum_core::NumericArray::from_column_major(
                adytum_core::Dims::empty(),
                Vec::new(),
            )),
        }
    };
    let fields = vec![
        "Type".to_string(),
        "Id".to_string(),
        "FontSize".to_string(),
        "Title".to_string(),
        "XLabel".to_string(),
        "YLabel".to_string(),
        "Children".to_string(),
        "XLim".to_string(),
        "YLim".to_string(),
        "ZLim".to_string(),
        "CLim".to_string(),
    ];
    let font_size = current_figure_mut(&mut st)
        .map(|f| f.cur_mut().font_size.unwrap_or(10.0))
        .unwrap_or(10.0);
    let data = vec![
        Value::Char(adytum_core::CharArray::row("axes")),
        Value::scalar((fig_id as f64) * 1000.0 + (ax_id as f64) + 1.0),
        Value::scalar(font_size),
        Value::Char(adytum_core::CharArray::row(&title)),
        Value::Char(adytum_core::CharArray::row(&xlabel)),
        Value::Char(adytum_core::CharArray::row(&ylabel)),
        Value::scalar(children as f64),
        lim(xlim),
        lim(ylim),
        lim(zlim),
        lim(clim),
    ];
    Ok(Value::Struct(adytum_core::StructArray::from_column_major(
        adytum_core::Dims::scalar(),
        fields,
        data,
    )))
}

/// Builtin `loglog(x, y)`: line plot (axis log-scaling is not applied;
/// drawn in the same SVG/PNG pipeline as `plot`).
pub fn loglog(args: &[Value]) -> R {
    plot(args)
}

/// Builtin `semilogx(x, y)`: line plot (aliases `plot`).
pub fn semilogx(args: &[Value]) -> R {
    plot(args)
}

/// Builtin `semilogy(x, y)`: line plot (aliases `plot`).
pub fn semilogy(args: &[Value]) -> R {
    plot(args)
}

/// Builtin `stem(x, y)`: stem plot drawn as a line through the values.
pub fn stem(args: &[Value]) -> R {
    plot(args)
}

/// Builtin `stairs(x, y)`: step plot drawn as a line through the values.
pub fn stairs(args: &[Value]) -> R {
    plot(args)
}

/// Builtin `area(x, y)`: area plot drawn as a line through the values.
pub fn area(args: &[Value]) -> R {
    plot(args)
}

/// Builtin `barh(y)`: horizontal bar chart (drawn as bars on the axes).
pub fn barh(args: &[Value]) -> R {
    bar(args)
}

/// Builtin `errorbar(x, y, ...)`: error-bar plot (line through the values).
pub fn errorbar(args: &[Value]) -> R {
    plot(args)
}

/// Builtin `contour(Z)`: wireframe contour-style plot from a matrix.
pub fn contour(args: &[Value]) -> R {
    surf(args)
}

/// Builtin `contourf(Z)`: filled-contour style plot (wireframe).
pub fn contourf(args: &[Value]) -> R {
    surf(args)
}

/// Builtin `imagesc(Z)`: scaled image plot (wireframe grid).
fn vector_f64(v: &Value) -> Option<Vec<f64>> {
    match v {
        Value::Double(a) => Some(a.data().to_vec()),
        Value::Single(a) => Some(a.data().iter().map(|&x| x as f64).collect()),
        Value::Int(a) => Some(a.data().iter().map(|&x| x as f64).collect()),
        Value::Logical(a) => Some(
            a.data()
                .iter()
                .map(|&b| if b { 1.0 } else { 0.0 })
                .collect(),
        ),
        _ => None,
    }
}

fn vector_range(v: &Value) -> Option<(f64, f64)> {
    let data = vector_f64(v)?;
    if data.is_empty() {
        return None;
    }
    let lo = data.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    Some(if hi > lo {
        (lo, hi)
    } else {
        (lo - 0.5, hi + 0.5)
    })
}

fn matrix_row_major(v: &Value, who: &str) -> Result<(Vec<f64>, usize, usize), AdytumError> {
    let dims = v.dims();
    let (rows, cols) = (dims.rows(), dims.cols());
    let data = vector_f64(v).ok_or_else(|| {
        rt_error(
            "Adytum:InvalidArgument",
            format!("{who}: expected a numeric matrix, got {}", v.class_name()),
        )
    })?;
    let mut z = vec![0.0; rows * cols];
    for r in 0..rows {
        for c in 0..cols {
            z[r * cols + c] = data[c * rows + r];
        }
    }
    Ok((z, rows, cols))
}

fn imagesc_impl(who: &str, args: &[Value]) -> R {
    if args.is_empty() {
        return Err(rt_error(
            "Adytum:InvalidCall",
            format!("{who}: expected a matrix"),
        ));
    }
    let (c_val, xr, yr) = if args.len() == 1 {
        let dims = args[0].dims();
        (
            &args[0],
            (0.5, dims.cols() as f64 + 0.5),
            (0.5, dims.rows() as f64 + 0.5),
        )
    } else if args.len() >= 3 {
        let xr = vector_range(&args[0]).ok_or_else(|| {
            rt_error(
                "Adytum:InvalidArgument",
                format!("{who}: x must be a numeric vector"),
            )
        })?;
        let yr = vector_range(&args[1]).ok_or_else(|| {
            rt_error(
                "Adytum:InvalidArgument",
                format!("{who}: y must be a numeric vector"),
            )
        })?;
        (&args[2], xr, yr)
    } else {
        return Err(rt_error(
            "Adytum:InvalidCall",
            format!("{who}: expected {who}(C) or {who}(x, y, C)"),
        ));
    };
    let (z, rows, cols) = matrix_row_major(c_val, who)?;
    if rows == 0 || cols == 0 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            format!("{who}: matrix must not be empty"),
        ));
    }
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let fig = current_figure_mut(&mut st)
        .ok_or_else(|| rt_error("Adytum:InvalidCall", format!("{who}: no current figure")))?;
    let hold = fig.hold;
    let ax = fig.cur_mut();
    if !hold {
        ax.clear_series();
    }
    ax.heatmap = Some(Heatmap {
        z,
        rows,
        cols,
        x_range: xr,
        y_range: yr,
    });
    Ok(graphics_handle("surface"))
}

/// Builtin `imagesc(C)` / `imagesc(x, y, C)`: scalar-mapped heatmap (NaN cells
/// stay blank). Row 0 is drawn at the top.
pub fn imagesc(args: &[Value]) -> R {
    imagesc_impl("imagesc", args)
}

/// Builtin `pcolor(...)`: same heatmap implementation as `imagesc`.
pub fn pcolor(args: &[Value]) -> R {
    imagesc_impl("pcolor", args)
}

/// Builtin `colormap`: query the current map, set a named map, or set an m×3 matrix.
pub fn colormap(args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if args.is_empty() {
        let fig = current_figure_mut(&mut st)
            .ok_or_else(|| rt_error("Adytum:InvalidCall", "colormap: no current figure"))?;
        return Ok(fig.cur_mut().cmap.to_value());
    }
    let cmap = match &args[0] {
        Value::Char(a) => Cmap::by_name(&a.as_string()),
        Value::String(a) => Cmap::by_name(&a.data().first().cloned().unwrap_or_default()),
        Value::Double(a) => {
            let dims = a.dims();
            let (rows, cols) = (dims.rows(), dims.cols());
            if rows == 0 || cols != 3 {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    "colormap: matrix must be m-by-3",
                ));
            }
            let data = a.data();
            let mut table = Vec::with_capacity(rows);
            for r in 0..rows {
                let mut row = [0.0f64; 3];
                for c in 0..3 {
                    let v = data[r + c * rows];
                    if !v.is_finite() || !(0.0..=1.0).contains(&v) {
                        return Err(rt_error(
                            "Adytum:InvalidArgument",
                            "colormap: matrix values must be in [0,1]",
                        ));
                    }
                    row[c] = v;
                }
                table.push(row);
            }
            Cmap::from_matrix(&table)
        }
        _ => None,
    }
    .ok_or_else(|| {
        rt_error(
            "Adytum:InvalidArgument",
            "colormap: expected a colormap name or m-by-3 matrix (adytum, gray, hot, jet, parula, cool)",
        )
    })?;
    let fig = current_figure_mut(&mut st)
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "colormap: no current figure"))?;
    fig.cur_mut().cmap = cmap;
    Ok(Value::empty_double())
}

/// Builtin `colorbar` / `colorbar('off')`: toggles the colour bar.
pub fn colorbar(args: &[Value]) -> R {
    let on = match args.first() {
        Some(Value::Char(a)) => !a.as_string().eq_ignore_ascii_case("off"),
        _ => true,
    };
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let fig = current_figure_mut(&mut st)
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "colorbar: no current figure"))?;
    fig.cur_mut().show_colorbar = on;
    Ok(graphics_handle("colorbar"))
}

/// Builtin `clim([lo hi])` / `caxis([lo hi])`: sets the colour limits.
pub fn caxis(args: &[Value]) -> R {
    let v = args
        .first()
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "clim: expected [lo hi]"))?;
    let limits = vector_f64(v)
        .ok_or_else(|| rt_error("Adytum:InvalidArgument", "clim: limits must be numeric"))?;
    if limits.len() != 2 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "clim: expected a two-element vector [lo hi]",
        ));
    }
    let (lo, hi) = (limits[0], limits[1]);
    if !(lo.is_finite() && hi.is_finite()) || lo >= hi {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "clim: limits must be finite and satisfy lo < hi",
        ));
    }
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let fig = current_figure_mut(&mut st)
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "clim: no current figure"))?;
    fig.cur_mut().clim = Some((lo, hi));
    Ok(Value::empty_double())
}

/// Builtin `box(on|off)`: toggles or sets the axes box outline.
pub fn box_fn(args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let enable = match args.first().map(text_of).as_deref() {
        Some("on") => Some(true),
        Some("off") => Some(false),
        _ => None,
    };
    if let Some(fig) = current_figure_mut(&mut st) {
        let axes = fig.cur_mut();
        axes.box_on = enable.unwrap_or(!axes.box_on);
    }
    Ok(Value::empty_double())
}

/// Builtin `zlabel(text)`: accepted for compatibility (3D axes labels are
/// not rendered).
pub fn zlabel(args: &[Value]) -> R {
    let text = first(args).map(text_of).unwrap_or_default();
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(fig) = current_figure_mut(&mut st) {
        fig.cur_mut().zlabel = text.clone();
    }
    Ok(text_handle_role(&text, "ZLabel"))
}

/// Builtin `yyaxis(left|right)`: accepted for compatibility (single y-axis).
pub fn yyaxis(_args: &[Value]) -> R {
    Ok(Value::empty_double())
}

/// Builtin `subplot(m, n, k)`: selects the k-th cell of an m×n grid.
pub fn subplot(args: &[Value]) -> R {
    if args.len() < 3 {
        return Err(rt_error(
            "Adytum:InvalidCall",
            "subplot: expected (m, n, k)",
        ));
    }
    let m = args[0].as_f64().unwrap_or(1.0).max(1.0) as usize;
    let n = args[1].as_f64().unwrap_or(1.0).max(1.0) as usize;
    let k = args[2].as_f64().unwrap_or(1.0).max(1.0) as usize;
    if k > m * n {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "subplot: index must not exceed m*n",
        ));
    }
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(fig) = current_figure_mut(&mut st) {
        if fig.layout != Some((m, n)) {
            // New grid: reset the axes list to m*n empty cells.
            fig.axes = vec![Axes::default(); m * n];
            fig.layout = Some((m, n));
        }
        while fig.axes.len() < m * n {
            fig.axes.push(Axes::default());
        }
        // Default Position for each grid cell (left margin 0.13, right 0.05,
        // bottom 0.11, top 0.05, gap 0.05).
        if m > 1 || n > 1 {
            let gap = 0.05;
            let w = (1.0 - 0.13 - 0.05 - (n as f64 - 1.0) * gap) / n as f64;
            let h = (1.0 - 0.11 - 0.05 - (m as f64 - 1.0) * gap) / m as f64;
            for (idx, ax) in fig.axes.iter_mut().enumerate().take(m * n) {
                let row = idx / n;
                let col = idx % n;
                let x = 0.13 + col as f64 * (w + gap);
                let y = 1.0 - 0.05 - h - row as f64 * (h + gap);
                ax.position = Some([x, y, w, h]);
            }
        }
        fig.current = k - 1;
    }
    let fig_id = st.current;
    Ok(axes_handle_value(fig_id, k - 1))
}

/// Builtin `ishold`: true when the current axes hold state is on.
pub fn ishold(_args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let on = current_figure_mut(&mut st).map(|f| f.hold).unwrap_or(false);
    Ok(Value::logical_scalar(on))
}

/// Builtin `cla`: clears the current axes (children and heatmap).
pub fn cla(_args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(fig) = current_figure_mut(&mut st) {
        fig.cur_mut().clear_series();
    }
    Ok(Value::empty_double())
}

/// Builtin `hold`: toggles or sets line holding on the current figure.
pub fn hold(args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let enable = match args.first().map(text_of).as_deref() {
        Some("on") => Some(true),
        Some("off") => Some(false),
        _ => None,
    };
    if let Some(fig) = current_figure_mut(&mut st) {
        fig.hold = enable.unwrap_or(!fig.hold);
    }
    Ok(Value::empty_double())
}

/// Builtin `grid`: toggles or sets the grid on the current axes.
pub fn grid(args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let enable = match args.first().map(text_of).as_deref() {
        Some("on") => Some(true),
        Some("off") => Some(false),
        _ => None,
    };
    if let Some(fig) = current_figure_mut(&mut st) {
        let axes = fig.cur_mut();
        axes.grid = enable.unwrap_or(!axes.grid);
    }
    Ok(Value::empty_double())
}

/// Builtin `title`: sets the axes title.
pub fn title(args: &[Value]) -> R {
    let text = first(args).map(text_of).unwrap_or_default();
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(fig) = current_figure_mut(&mut st) {
        fig.cur_mut().title = text.clone();
    }
    Ok(text_handle_role(&text, "Title"))
}

/// Builtin `xlabel`: sets the x-axis label.
pub fn xlabel(args: &[Value]) -> R {
    let text = first(args).map(text_of).unwrap_or_default();
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(fig) = current_figure_mut(&mut st) {
        fig.cur_mut().xlabel = text.clone();
    }
    Ok(text_handle_role(&text, "XLabel"))
}

/// Builtin `ylabel`: sets the y-axis label.
pub fn ylabel(args: &[Value]) -> R {
    let text = first(args).map(text_of).unwrap_or_default();
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(fig) = current_figure_mut(&mut st) {
        fig.cur_mut().ylabel = text.clone();
    }
    Ok(text_handle_role(&text, "YLabel"))
}

/// Builtin `legend`: sets legend labels for the current axes.
pub fn legend(args: &[Value]) -> R {
    let mut labels: Vec<String> = Vec::new();
    for arg in args {
        if let Value::Cell(c) = arg {
            for item in c.data() {
                labels.push(text_of(item));
            }
        } else {
            labels.push(text_of(arg));
        }
    }
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    if let Some(fig) = current_figure_mut(&mut st) {
        fig.cur_mut().legend = labels;
    }
    Ok(graphics_handle("legend"))
}

/// Builtin `axis`: numeric limits or string modes (`equal/off/on/square/tight/auto`).
pub fn axis(args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let mut rest: &[Value] = args;
    if !rest.is_empty() && is_axes_handle(&rest[0]) {
        select_axes_from_handle(&mut st, &rest[0]);
        rest = &rest[1..];
    }
    if rest.is_empty() {
        let lim = current_figure_mut(&mut st)
            .map(|fig| tight_bounds(fig.cur_mut()))
            .unwrap_or([0.0, 1.0, 0.0, 1.0]);
        return Ok(Value::Double(adytum_core::NumericArray::from_column_major(
            adytum_core::Dims::matrix(1, 4),
            lim.to_vec(),
        )));
    }
    for arg in rest {
        let is_text = matches!(arg, Value::Char(_) | Value::String(_));
        if is_text {
            let mode = text_of(arg).to_ascii_lowercase();
            let Some(fig) = current_figure_mut(&mut st) else {
                break;
            };
            let axes = fig.cur_mut();
            match mode.as_str() {
                "auto" => {
                    axes.xlim = None;
                    axes.ylim = None;
                    axes.axis_equal = false;
                    axes.axis_square = false;
                    axes.axis_tight = false;
                }
                "equal" => axes.axis_equal = true,
                "square" => axes.axis_square = true,
                "tight" => {
                    axes.axis_tight = true;
                    let tb = tight_bounds(axes);
                    axes.xlim = Some((tb[0], tb[1]));
                    axes.ylim = Some((tb[2], tb[3]));
                }
                "off" => {
                    axes.axis_off = true;
                    axes.visible_off = true;
                }
                "on" => {
                    axes.axis_off = false;
                    axes.visible_off = false;
                }
                "normal" => {
                    axes.axis_equal = false;
                    axes.axis_square = false;
                    axes.axis_tight = false;
                }
                "image" => {
                    axes.axis_equal = true;
                    axes.axis_tight = true;
                }
                "ij" | "xy" | "vis3d" => {}
                other => {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        format!("axis: unknown mode '{other}'"),
                    ));
                }
            }
            continue;
        }
        let lim = real_vec(arg)?;
        if lim.len() >= 4 {
            if let Some(fig) = current_figure_mut(&mut st) {
                let axes = fig.cur_mut();
                axes.xlim = Some((lim[0], lim[1]));
                axes.ylim = Some((lim[2], lim[3]));
            }
        } else if lim.len() == 2 {
            if let Some(fig) = current_figure_mut(&mut st) {
                fig.cur_mut().xlim = Some((lim[0], lim[1]));
            }
        } else {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "axis: expected [xmin xmax ymin ymax] or a mode string",
            ));
        }
    }
    Ok(Value::empty_double())
}

/// Builtin `xlim([xmin xmax])`, `xlim(ax, ...)` or `x = xlim`.
pub fn xlim(args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let mut rest: &[Value] = args;
    if !rest.is_empty() && is_axes_handle(&rest[0]) {
        select_axes_from_handle(&mut st, &rest[0]);
        rest = &rest[1..];
    }
    if rest.is_empty() {
        let lim = current_figure_mut(&mut st)
            .map(|fig| tight_bounds(fig.cur_mut()))
            .unwrap_or([0.0, 1.0, 0.0, 1.0]);
        return Ok(lim_value(Some((lim[0], lim[1]))));
    }
    if matches!(&rest[0], Value::Char(_) | Value::String(_))
        && text_of(&rest[0]).eq_ignore_ascii_case("auto")
    {
        if let Some(fig) = current_figure_mut(&mut st) {
            fig.cur_mut().xlim = None;
        }
        return Ok(Value::empty_double());
    }
    let lim = real_vec(&rest[0])?;
    if lim.len() >= 2 {
        if let Some(fig) = current_figure_mut(&mut st) {
            fig.cur_mut().xlim = Some((lim[0], lim[1]));
        }
    }
    Ok(Value::empty_double())
}

/// Builtin `ylim([ymin ymax])`, `ylim(ax, ...)` or `y = ylim`.
pub fn ylim(args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let mut rest: &[Value] = args;
    if !rest.is_empty() && is_axes_handle(&rest[0]) {
        select_axes_from_handle(&mut st, &rest[0]);
        rest = &rest[1..];
    }
    if rest.is_empty() {
        let lim = current_figure_mut(&mut st)
            .map(|fig| tight_bounds(fig.cur_mut()))
            .unwrap_or([0.0, 1.0, 0.0, 1.0]);
        return Ok(lim_value(Some((lim[2], lim[3]))));
    }
    if matches!(&rest[0], Value::Char(_) | Value::String(_))
        && text_of(&rest[0]).eq_ignore_ascii_case("auto")
    {
        if let Some(fig) = current_figure_mut(&mut st) {
            fig.cur_mut().ylim = None;
        }
        return Ok(Value::empty_double());
    }
    let lim = real_vec(&rest[0])?;
    if lim.len() >= 2 {
        if let Some(fig) = current_figure_mut(&mut st) {
            fig.cur_mut().ylim = Some((lim[0], lim[1]));
        }
    }
    Ok(Value::empty_double())
}

/// Bar width derived from the spacing of consecutive x positions.
fn bar_width(xs: &[f64]) -> f64 {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for &x in xs {
        if x.is_finite() {
            lo = lo.min(x);
            hi = hi.max(x);
        }
    }
    if !lo.is_finite() || xs.len() < 2 {
        return 0.8;
    }
    let step = (hi - lo) / (xs.len() - 1) as f64;
    if step > 0.0 { step * 0.8 } else { 0.8 }
}

/// Computes data limits for one axes (including bar extents and overrides).
fn bounds(axes: &Axes) -> [f64; 4] {
    bounds_impl(axes, true)
}

/// Data limits without the 5% display padding (for xlim/ylim queries).
fn tight_bounds(axes: &Axes) -> [f64; 4] {
    bounds_impl(axes, false)
}

fn bounds_impl(axes: &Axes, pad: bool) -> [f64; 4] {
    let mut xmin = f64::INFINITY;
    let mut xmax = f64::NEG_INFINITY;
    let mut ymin = f64::INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    if let Some(hm) = &axes.heatmap {
        xmin = xmin.min(hm.x_range.0);
        xmax = xmax.max(hm.x_range.1);
        ymin = ymin.min(hm.y_range.0);
        ymax = ymax.max(hm.y_range.1);
    }
    for sh in &axes.shapes {
        xmin = xmin.min(sh.x).min(sh.x + sh.w);
        xmax = xmax.max(sh.x).max(sh.x + sh.w);
        ymin = ymin.min(sh.y).min(sh.y + sh.h);
        ymax = ymax.max(sh.y).max(sh.y + sh.h);
    }
    for tx in &axes.texts {
        if tx.x.is_finite() && tx.y.is_finite() {
            xmin = xmin.min(tx.x);
            xmax = xmax.max(tx.x);
            ymin = ymin.min(tx.y);
            ymax = ymax.max(tx.y);
        }
    }
    for poly in &axes.polygons {
        for (&x, &y) in poly.xs.iter().zip(poly.ys.iter()) {
            if x.is_finite() && y.is_finite() {
                xmin = xmin.min(x);
                xmax = xmax.max(x);
                ymin = ymin.min(y);
                ymax = ymax.max(y);
            }
        }
    }
    for line in &axes.lines {
        for &x in &line.xs {
            if x.is_finite() {
                xmin = xmin.min(x);
                xmax = xmax.max(x);
            }
        }
        for &y in &line.ys {
            if y.is_finite() {
                ymin = ymin.min(y);
                ymax = ymax.max(y);
            }
        }
    }
    for p in &axes.points {
        for &x in &p.xs {
            if x.is_finite() {
                xmin = xmin.min(x);
                xmax = xmax.max(x);
            }
        }
        for &y in &p.ys {
            if y.is_finite() {
                ymin = ymin.min(y);
                ymax = ymax.max(y);
            }
        }
    }
    for line3 in &axes.lines3d {
        for &(x, y, z) in &line3.pts {
            let (u, v) = project3(x, y, z);
            if u.is_finite() && v.is_finite() {
                xmin = xmin.min(u);
                xmax = xmax.max(u);
                ymin = ymin.min(v);
                ymax = ymax.max(v);
            }
        }
    }
    for b in &axes.bars {
        let w = b.bar_width();
        for (i, (&x, &h)) in b.xs.iter().zip(b.heights.iter()).enumerate() {
            if x.is_finite() {
                xmin = xmin.min(x - w / 2.0);
                xmax = xmax.max(x + w / 2.0);
            }
            let base = b.bottom_at(i);
            let top = base + h;
            if base.is_finite() && top.is_finite() {
                ymin = ymin.min(base.min(top).min(0.0));
                ymax = ymax.max(base.max(top).max(0.0));
            }
        }
    }
    if !xmin.is_finite() {
        xmin = 0.0;
        xmax = 1.0;
    }
    if !ymin.is_finite() {
        ymin = 0.0;
        ymax = 1.0;
    }
    if xmin == xmax {
        xmin -= 0.5;
        xmax += 0.5;
    }
    if ymin == ymax {
        ymin -= 0.5;
        ymax += 0.5;
    }
    let (px, py) = if pad {
        ((xmax - xmin) * 0.05, (ymax - ymin) * 0.05)
    } else {
        (0.0, 0.0)
    };
    let mut data = [xmin - px, xmax + px, ymin - py, ymax + py];
    if let Some((a, b)) = axes.xlim {
        if a.is_finite() && b.is_finite() && a != b {
            data[0] = a;
            data[1] = b;
        }
    }
    if let Some((a, b)) = axes.ylim {
        if a.is_finite() && b.is_finite() && a != b {
            data[2] = a;
            data[3] = b;
        }
    }
    data
}

fn map_point(x: f64, y: f64, data: &[f64; 4], box_px: &[f64; 4]) -> (i32, i32) {
    let sx = box_px[0] + (x - data[0]) / (data[1] - data[0]) * (box_px[1] - box_px[0]);
    let sy = box_px[3] - (y - data[2]) / (data[3] - data[2]) * (box_px[3] - box_px[2]);
    (sx.round() as i32, sy.round() as i32)
}

fn escape_text(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn axes_box(fig: &Figure, index: usize) -> [f64; 4] {
    match fig.layout {
        Some((m, n)) if m * n > 1 => {
            let total_w = (WIDTH - 40) as f64;
            let total_h = (HEIGHT - 30) as f64;
            let cw = total_w / n as f64;
            let ch = total_h / m as f64;
            let row = index / n;
            let col = index % n;
            let pad = 28.0;
            let x0 = 20.0 + col as f64 * cw + pad;
            let x1 = 20.0 + (col + 1) as f64 * cw - pad;
            let y0 = 15.0 + row as f64 * ch + pad;
            let y1 = 15.0 + (row + 1) as f64 * ch - pad;
            [x0, x1, y0, y1]
        }
        _ => {
            let show_bar = fig
                .axes
                .get(index)
                .map(|a| a.show_colorbar)
                .unwrap_or(false);
            let right = if show_bar {
                WIDTH as f64 - 100.0
            } else {
                (WIDTH - 16) as f64
            };
            [64.0, right, 36.0, (HEIGHT - 48) as f64]
        }
    }
}

/// Renders a figure as a standalone SVG document.
fn render_svg(fig: &Figure) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"480\" viewBox=\"0 0 640 480\">\n",
    );
    out.push_str("<rect width=\"640\" height=\"480\" fill=\"#ffffff\"/>\n");
    if !fig.sgtitle.is_empty() {
        out.push_str(&format!(
            "<text x=\"320\" y=\"16\" text-anchor=\"middle\" font-size=\"15\" font-weight=\"bold\" font-family=\"Adytum Sans, PingFang SC, Noto Sans CJK SC, sans-serif\">{}</text>\n",
            escape_text(&fig.sgtitle)
        ));
    }
    let naxes = fig.axes.len().max(1);
    for idx in 0..naxes {
        let axes = &fig.axes[idx];
        let data = bounds(axes);
        let box_px = axes_box(fig, idx);
        let (x0, x1, y0, y1) = (box_px[0], box_px[1], box_px[2], box_px[3]);
        out.push_str(&format!(
            "<rect x=\"{x0}\" y=\"{y0}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#222222\"/>\n",
            x1 - x0,
            y1 - y0
        ));
        if axes.grid {
            for k in 1..5 {
                let x = x0 + (x1 - x0) * k as f64 / 5.0;
                let y = y0 + (y1 - y0) * k as f64 / 5.0;
                out.push_str(&format!(
                    "<line x1=\"{x}\" y1=\"{y0}\" x2=\"{x}\" y2=\"{y1}\" stroke=\"#dddddd\"/>\n",
                ));
                out.push_str(&format!(
                    "<line x1=\"{x0}\" y1=\"{y}\" x2=\"{x1}\" y2=\"{y}\" stroke=\"#dddddd\"/>\n",
                ));
            }
        }
        // Lines (styled: colour, width, dash pattern, markers).
        for line in &axes.lines {
            let mut coords: Vec<(i32, i32)> = Vec::new();
            for (&x, &y) in line.xs.iter().zip(line.ys.iter()) {
                if !x.is_finite() || !y.is_finite() {
                    continue;
                }
                coords.push(map_point(x, y, &data, &box_px));
            }
            if coords.is_empty() {
                continue;
            }
            let points: Vec<String> = coords.iter().map(|(x, y)| format!("{x},{y}")).collect();
            let col = rgb_hex(line.color_rgb);
            let dash = match line.style.dash_pattern() {
                Some(pat) => {
                    let parts: Vec<String> = pat.iter().map(|v| format!("{v:.0}")).collect();
                    format!(" stroke-dasharray=\"{}\"", parts.join(","))
                }
                None => String::new(),
            };
            out.push_str(&format!(
                "<polyline fill=\"none\" stroke=\"{col}\" stroke-width=\"{:.1}\"{dash} points=\"{}\"/>\n",
                line.width,
                points.join(" ")
            ));
            if line.marker != Marker::None {
                for &(sx, sy) in &coords {
                    out.push_str(&svg_marker(line.marker, sx, sy, line.marker_size, &col));
                }
            }
        }
        // 3D lines (projected onto the 2D axes).
        for line3 in &axes.lines3d {
            let points: Vec<String> = line3
                .pts
                .iter()
                .filter(|(x, y, z)| x.is_finite() && y.is_finite() && z.is_finite())
                .map(|&(x, y, z)| {
                    let (u, v) = project3(x, y, z);
                    let (sx, sy) = map_point(u, v, &data, &box_px);
                    format!("{sx},{sy}")
                })
                .collect();
            if points.is_empty() {
                continue;
            }
            out.push_str(&format!(
                "<polyline fill=\"none\" stroke=\"{}\" stroke-width=\"2\" points=\"{}\"/>\n",
                PALETTE[line3.color % PALETTE.len()],
                points.join(" ")
            ));
        }
        // Scatter points.
        for p in &axes.points {
            let color = rgb_hex(p.color_rgb);
            for (i, (&x, &y)) in p.xs.iter().zip(p.ys.iter()).enumerate() {
                if !x.is_finite() || !y.is_finite() {
                    continue;
                }
                let (sx, sy) = map_point(x, y, &data, &box_px);
                out.push_str(&svg_marker(p.marker, sx, sy, p.size_at(i), &color));
            }
        }
        // Bars.
        for b in &axes.bars {
            let color = PALETTE[b.color % PALETTE.len()];
            let w = b.bar_width();
            for (i, (&x, &h)) in b.xs.iter().zip(b.heights.iter()).enumerate() {
                let base = b.bottom_at(i);
                let top = base + h;
                if !x.is_finite() || !base.is_finite() || !top.is_finite() {
                    continue;
                }
                let (px0, _) = map_point(x - w / 2.0, 0.0, &data, &box_px);
                let (px1, _) = map_point(x + w / 2.0, 0.0, &data, &box_px);
                let (_, py0) = map_point(x, base, &data, &box_px);
                let (_, py1) = map_point(x, top, &data, &box_px);
                out.push_str(&format!(
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{color}\"/>\n",
                    px0.min(px1),
                    py0.min(py1),
                    (px1 - px0).abs(),
                    (py1 - py0).abs()
                ));
            }
        }
        if let Some(hm) = &axes.heatmap {
            let (lo, hi) = hm.clim_range(axes.clim);
            let cw = (x1 - x0) / hm.cols.max(1) as f64;
            let ch = (y1 - y0) / hm.rows.max(1) as f64;
            for r in 0..hm.rows {
                for c in 0..hm.cols {
                    let v = hm.z[r * hm.cols + c];
                    let Some(idx) = hm.color_index(v, axes.clim) else {
                        continue;
                    };
                    let col = axes.cmap.lut[idx];
                    out.push_str(&format!(
                        "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"#{:02x}{:02x}{:02x}\"/>\n",
                        x0 + c as f64 * cw,
                        y0 + r as f64 * ch,
                        cw,
                        ch,
                        col[0], col[1], col[2]
                    ));
                }
            }
            if axes.show_colorbar {
                let bx0 = x1 + 6.0;
                for i in 0..CMAP_LEVELS {
                    let ys = y0 + (y1 - y0) * i as f64 / CMAP_LEVELS as f64;
                    let ye = y0 + (y1 - y0) * (i + 1) as f64 / CMAP_LEVELS as f64;
                    let col = axes.cmap.lut[CMAP_LEVELS - 1 - i];
                    out.push_str(&format!(
                        "<rect x=\"{bx0:.2}\" y=\"{ys:.2}\" width=\"16.00\" height=\"{:.2}\" fill=\"#{:02x}{:02x}{:02x}\"/>\n",
                        (ye - ys).max(0.5),
                        col[0], col[1], col[2]
                    ));
                }
                for k in 0..5 {
                    let frac = k as f64 / 4.0;
                    let ty = y1 - frac * (y1 - y0);
                    let val = lo + frac * (hi - lo);
                    out.push_str(&format!(
                        "<text x=\"{:.2}\" y=\"{:.2}\" font-size=\"10\" font-family=\"Adytum Sans, PingFang SC, Noto Sans CJK SC, sans-serif\">{}</text>\n",
                        bx0 + 20.0,
                        ty + 3.0,
                        escape_text(&format_tick(val))
                    ));
                }
            }
        }
        for sh in &axes.shapes {
            let (px0, py0) = map_point(sh.x, sh.y, &data, &box_px);
            let (px1, py1) = map_point(sh.x + sh.w, sh.y + sh.h, &data, &box_px);
            let (xa, xb) = (px0.min(px1), px0.max(px1));
            let (ya, yb) = (py0.min(py1), py0.max(py1));
            let fill = sh.face.map(rgb_hex).unwrap_or_else(|| "none".to_string());
            let stroke = sh.edge.map(rgb_hex).unwrap_or_else(|| "none".to_string());
            if sh.curvature[0] > 0.0 || sh.curvature[1] > 0.0 {
                out.push_str(&format!(
                    "<ellipse cx=\"{:.1}\" cy=\"{:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" fill=\"{fill}\" stroke=\"{stroke}\"/>\n",
                    (xa + xb) as f64 / 2.0,
                    (ya + yb) as f64 / 2.0,
                    (xb - xa) as f64 / 2.0,
                    (yb - ya) as f64 / 2.0
                ));
            } else {
                out.push_str(&format!(
                    "<rect x=\"{xa}\" y=\"{ya}\" width=\"{}\" height=\"{}\" fill=\"{fill}\" stroke=\"{stroke}\"/>\n",
                    xb - xa,
                    yb - ya
                ));
            }
        }
        for poly in &axes.polygons {
            let n = poly.xs.len().min(poly.ys.len());
            if n == 0 {
                continue;
            }
            let pts: Vec<String> = (0..n)
                .map(|i| {
                    let (px, py) = map_point(poly.xs[i], poly.ys[i], &data, &box_px);
                    format!("{px},{py}")
                })
                .collect();
            let fill = poly.face.map(rgb_hex).unwrap_or_else(|| "none".to_string());
            let stroke = poly.edge.map(rgb_hex).unwrap_or_else(|| "none".to_string());
            out.push_str(&format!(
                "<polygon points=\"{}\" fill=\"{fill}\" stroke=\"{stroke}\"/>\n",
                pts.join(" ")
            ));
        }
        for t in &axes.texts {
            if !t.x.is_finite() || !t.y.is_finite() {
                continue;
            }
            let (px, py) = map_point(t.x, t.y, &data, &box_px);
            out.push_str(&format!(
                "<text x=\"{px}\" y=\"{py}\" font-size=\"{:.0}\" fill=\"{}\" font-family=\"Adytum Sans, PingFang SC, Noto Sans CJK SC, sans-serif\">{}</text>\n",
                t.size,
                rgb_hex(t.color),
                escape_text(&t.text)
            ));
        }
        // Title and labels (placed relative to this cell).
        let cx = (x0 + x1) / 2.0;
        out.push_str(&format!(
            "<text x=\"{cx}\" y=\"{}\" text-anchor=\"middle\" font-size=\"16\" font-family=\"Adytum Sans, PingFang SC, Noto Sans CJK SC, sans-serif\">{}</text>\n",
            (y0 - 6.0).max(12.0),
            escape_text(&axes.title)
        ));
        out.push_str(&format!(
            "<text x=\"{cx}\" y=\"{}\" text-anchor=\"middle\" font-size=\"13\" font-family=\"Adytum Sans, PingFang SC, Noto Sans CJK SC, sans-serif\">{}</text>\n",
            (y1 + 16.0).min((HEIGHT - 2) as f64),
            escape_text(&axes.xlabel)
        ));
        out.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-size=\"13\" font-family=\"Adytum Sans, PingFang SC, Noto Sans CJK SC, sans-serif\" transform=\"rotate(-90 {} {})\">{}</text>\n",
            (x0 - 32.0).max(10.0),
            (y0 + y1) / 2.0,
            (x0 - 32.0).max(10.0),
            (y0 + y1) / 2.0,
            escape_text(&axes.ylabel)
        ));
        // Legend: one entry per line at the top-left inside the axes.
        for (i, label) in axes.legend.iter().enumerate() {
            out.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" font-size=\"12\" fill=\"#333333\" font-family=\"Adytum Sans, PingFang SC, Noto Sans CJK SC, sans-serif\">{}</text>\n",
                x0 + 6.0,
                y0 + 16.0 + 14.0 * i as f64,
                escape_text(label)
            ));
        }
    }
    for a in &fig.annotations {
        match a {
            Annotation::Textbox {
                x,
                y,
                w,
                h,
                text,
                size,
                color,
            } => {
                let x0 = x * WIDTH as f64;
                let y0 = (1.0 - (y + h)) * HEIGHT as f64;
                out.push_str(&format!(
                    "<rect x=\"{x0:.1}\" y=\"{y0:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"none\" stroke=\"#222222\"/>\n",
                    w * WIDTH as f64,
                    h * HEIGHT as f64
                ));
                out.push_str(&format!(
                    "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"{:.0}\" fill=\"{}\" font-family=\"Adytum Sans, PingFang SC, Noto Sans CJK SC, sans-serif\">{}</text>\n",
                    x0 + 4.0,
                    y0 + size + 2.0,
                    *size,
                    rgb_hex(*color),
                    escape_text(text)
                ));
            }
            Annotation::TextArrow {
                x1,
                y1,
                x2,
                y2,
                text,
                size,
                color,
            } => {
                let (p1x, p1y) = (x1 * WIDTH as f64, (1.0 - y1) * HEIGHT as f64);
                let (p2x, p2y) = (x2 * WIDTH as f64, (1.0 - y2) * HEIGHT as f64);
                out.push_str(&format!(
                    "<line x1=\"{p1x:.1}\" y1=\"{p1y:.1}\" x2=\"{p2x:.1}\" y2=\"{p2y:.1}\" stroke=\"{}\"/>\n",
                    rgb_hex(*color)
                ));
                out.push_str(&format!(
                    "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"{:.0}\" fill=\"{}\" font-family=\"Adytum Sans, PingFang SC, Noto Sans CJK SC, sans-serif\">{}</text>\n",
                    p1x + 4.0,
                    p1y - 4.0,
                    *size,
                    rgb_hex(*color),
                    escape_text(text)
                ));
            }
        }
    }
    out.push_str("</svg>\n");
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn png_chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + data.len());
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&crc32(&out[4..]).to_be_bytes());
    out
}

fn png_encode(width: usize, height: usize, rgb: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(width as u32).to_be_bytes());
    ihdr.extend_from_slice(&(height as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    out.extend(png_chunk(b"IHDR", &ihdr));
    let mut raw = Vec::with_capacity(height * (1 + width * 3));
    for y in 0..height {
        raw.push(0);
        raw.extend_from_slice(&rgb[y * width * 3..(y + 1) * width * 3]);
    }
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(&raw).unwrap();
    let idat = encoder.finish().unwrap();
    out.extend(png_chunk(b"IDAT", &idat));
    out.extend(png_chunk(b"IEND", &[]));
    out
}

fn hex_color(color: &str) -> (u8, u8, u8) {
    if color.len() == 7 && color.starts_with('#') {
        let r = u8::from_str_radix(&color[1..3], 16).unwrap_or(0);
        let g = u8::from_str_radix(&color[3..5], 16).unwrap_or(0);
        let b = u8::from_str_radix(&color[5..7], 16).unwrap_or(0);
        (r, g, b)
    } else {
        (0, 0, 0)
    }
}

fn put_pixel(rgb: &mut [u8], x: i32, y: i32, c: (u8, u8, u8)) {
    if x >= 0 && y >= 0 && (x as usize) < WIDTH && (y as usize) < HEIGHT {
        let i = ((y as usize) * WIDTH + (x as usize)) * 3;
        rgb[i] = c.0;
        rgb[i + 1] = c.1;
        rgb[i + 2] = c.2;
    }
}

fn fill_rect(rgb: &mut [u8], x0: i32, y0: i32, x1: i32, y1: i32, c: (u8, u8, u8)) {
    let (xa, xb) = (x0.min(x1), x0.max(x1));
    let (ya, yb) = (y0.min(y1), y0.max(y1));
    for y in ya..=yb {
        for x in xa..=xb {
            put_pixel(rgb, x, y, c);
        }
    }
}

fn dash_on(pat: &[f64], dist: f64) -> bool {
    let total: f64 = pat.iter().sum();
    if total <= 0.0 {
        return true;
    }
    let mut d = dist.rem_euclid(total);
    for (i, seg) in pat.iter().enumerate() {
        if d < *seg {
            return i % 2 == 0;
        }
        d -= *seg;
    }
    false
}

fn stamp_block(rgb: &mut [u8], x: i32, y: i32, w: i32, c: [u8; 3]) {
    let half = (w - 1) / 2;
    fill_rect(
        rgb,
        x - half,
        y - half,
        x - half + w - 1,
        y - half + w - 1,
        (c[0], c[1], c[2]),
    );
}

/// Draws one styled polyline segment; returns the arc length consumed.
#[allow(clippy::too_many_arguments)]
fn draw_segment_styled(
    rgb: &mut [u8],
    p0: (i32, i32),
    p1: (i32, i32),
    c: [u8; 3],
    w: i32,
    style: LineStyle,
    dist0: f64,
) -> f64 {
    let dx = (p1.0 - p0.0) as f64;
    let dy = (p1.1 - p0.1) as f64;
    let len = (dx * dx + dy * dy).sqrt();
    if style == LineStyle::Solid && w == 1 {
        draw_line(rgb, p0.0, p0.1, p1.0, p1.1, (c[0], c[1], c[2]));
        return len;
    }
    let steps = len.ceil().max(1.0) as i32;
    let pattern = style.dash_pattern();
    for k in 0..=steps {
        let t = k as f64 / steps.max(1) as f64;
        let x = p0.0 + (dx * t).round() as i32;
        let y = p0.1 + (dy * t).round() as i32;
        let on = match pattern {
            None => true,
            Some(pat) => dash_on(pat, dist0 + len * t),
        };
        if on {
            stamp_block(rgb, x, y, w, c);
        }
    }
    len
}

fn draw_styled_polyline(
    rgb: &mut [u8],
    pts: &[(i32, i32)],
    c: [u8; 3],
    width: f64,
    style: LineStyle,
) {
    let w = width.round().clamp(1.0, 20.0) as i32;
    if pts.is_empty() {
        return;
    }
    if pts.len() == 1 {
        stamp_block(rgb, pts[0].0, pts[0].1, w, c);
        return;
    }
    let mut dist = 0.0f64;
    for pair in pts.windows(2) {
        dist += draw_segment_styled(rgb, pair[0], pair[1], c, w, style, dist);
    }
}

fn draw_marker(rgb: &mut [u8], x: i32, y: i32, marker: Marker, size: f64, c: [u8; 3]) {
    let r = (size / 2.0).round().max(1.0) as i32;
    let col = (c[0], c[1], c[2]);
    match marker {
        Marker::None => {}
        Marker::Circle => {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx * dx + dy * dy <= r * r {
                        put_pixel(rgb, x + dx, y + dy, col);
                    }
                }
            }
        }
        Marker::Square => fill_rect(rgb, x - r, y - r, x + r, y + r, col),
        Marker::Diamond => {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs() + dy.abs() <= r {
                        put_pixel(rgb, x + dx, y + dy, col);
                    }
                }
            }
        }
        Marker::Plus => {
            for k in -r..=r {
                put_pixel(rgb, x + k, y, col);
                put_pixel(rgb, x, y + k, col);
            }
        }
    }
}

fn svg_marker(marker: Marker, sx: i32, sy: i32, size: f64, col: &str) -> String {
    let r = (size / 2.0).round().max(1.0) as i32;
    match marker {
        Marker::None => String::new(),
        Marker::Circle => format!("<circle cx=\"{sx}\" cy=\"{sy}\" r=\"{r}\" fill=\"{col}\"/>\n"),
        Marker::Square => format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{col}\"/>\n",
            sx - r,
            sy - r,
            2 * r,
            2 * r
        ),
        Marker::Diamond => format!(
            "<polygon points=\"{sx},{} {} ,{sy} {sx},{} {} ,{sy}\" fill=\"{col}\"/>\n",
            sy - r,
            sx + r,
            sy + r,
            sx - r
        ),
        Marker::Plus => format!(
            "<line x1=\"{}\" y1=\"{sy}\" x2=\"{}\" y2=\"{sy}\" stroke=\"{col}\" stroke-width=\"1\"/>\n<line x1=\"{sx}\" y1=\"{}\" x2=\"{sx}\" y2=\"{}\" stroke=\"{col}\" stroke-width=\"1\"/>\n",
            sx - r,
            sx + r,
            sy - r,
            sy + r
        ),
    }
}

fn draw_line(rgb: &mut [u8], mut x0: i32, mut y0: i32, x1: i32, y1: i32, c: (u8, u8, u8)) {
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        put_pixel(rgb, x0, y0, c);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

/// Renders a figure as a pixel RGB PNG (axes, grid, lines, points, bars).
/// Layout boxes of drawn text (for tests and diagnostics).
#[derive(Default)]
struct TextLayout {
    boxes: Vec<[i32; 4]>,
}

/// Horizontal alignment anchor for text drawing.
#[derive(Clone, Copy)]
pub enum TextAlign {
    /// The anchor is the left edge of the text.
    Left,
    /// The anchor is the horizontal center of the text.
    Center,
    /// The anchor is the right edge of the text.
    Right,
}

fn glyph_index(ch: char) -> usize {
    let code = ch as u32;
    if (0x20..=0x7E).contains(&code) {
        (code - 0x20) as usize
    } else {
        (0x3F - 0x20) as usize
    }
}

/// Draws text with the 8x8 cell dot-matrix font. `scale` 1 -> 8 px tall
/// glyphs, 2 -> 16 px. Supports `\n`; non-ASCII characters draw as '?'.
#[allow(clippy::too_many_arguments)]
fn draw_text(
    rgb: &mut [u8],
    layout: &mut TextLayout,
    x: i32,
    y: i32,
    text: &str,
    scale: usize,
    color: (u8, u8, u8),
    align: TextAlign,
) {
    if text.is_empty() {
        return;
    }
    let scale = scale.max(1) as i32;
    let advance = 6 * scale;
    let line_h = 10 * scale;
    let lines: Vec<&str> = text.split('\n').collect();
    let max_chars = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as i32;
    let width = (max_chars * advance - scale).max(0);
    let start_x = match align {
        TextAlign::Left => x,
        TextAlign::Center => x - width / 2,
        TextAlign::Right => x - width,
    };
    let mut cursor_y = y;
    for line in lines {
        if !line.is_ascii() {
            // Lines with CJK/other non-ASCII run through the system-font
            // renderer (self-written TTF parser + rasterizer).
            let px = (8 * scale) as u16;
            let face = crate::font::system_face();
            let adv = crate::font::text_ink(
                face.as_deref(),
                line,
                px,
                rgb,
                WIDTH,
                HEIGHT,
                x,
                cursor_y,
                color,
                align,
            );
            let lx0 = match align {
                TextAlign::Left => x,
                TextAlign::Center => x - adv / 2,
                TextAlign::Right => x - adv,
            };
            layout
                .boxes
                .push([lx0, cursor_y, lx0 + adv, cursor_y + 8 * scale]);
            cursor_y += line_h;
            continue;
        }
        let mut cursor_x = start_x;
        for ch in line.chars() {
            let glyph = FONT8X8[glyph_index(ch)];
            for (row_idx, row) in glyph.iter().enumerate() {
                for col in 0..5 {
                    if row & (0x80 >> col) != 0 {
                        let px = cursor_x + col * scale;
                        let py = cursor_y + row_idx as i32 * scale;
                        for dy in 0..scale {
                            for dx in 0..scale {
                                put_pixel(rgb, px + dx, py + dy, color);
                            }
                        }
                    }
                }
            }
            cursor_x += advance;
        }
        layout
            .boxes
            .push([start_x, cursor_y, start_x + width, cursor_y + 8 * scale]);
        cursor_y += line_h;
    }
}

/// Draws text rotated 90 degrees counter-clockwise (y label), reading upwards.
fn draw_text_vertical(
    rgb: &mut [u8],
    layout: &mut TextLayout,
    x: i32,
    y_bottom: i32,
    text: &str,
    color: (u8, u8, u8),
) {
    let n = text.chars().count() as i32;
    if n == 0 {
        return;
    }
    let total_h = n * 6 - 1;
    for (ci, ch) in text.chars().enumerate() {
        let glyph = FONT8X8[glyph_index(ch)];
        for (row_idx, row) in glyph.iter().enumerate() {
            for col in 0..5 {
                if row & (0x80 >> col) != 0 {
                    let px = x + row_idx as i32;
                    let py = y_bottom - (ci as i32 * 6 + (4 - col));
                    put_pixel(rgb, px, py, color);
                }
            }
        }
    }
    layout
        .boxes
        .push([x, y_bottom - total_h, x + 8, y_bottom + 1]);
}

/// Compact tick label: 3 significant digits scientific for very large or
/// small magnitudes, otherwise up to 4 decimals with trailing zeros trimmed.
fn format_tick(v: f64) -> String {
    if !v.is_finite() {
        return format!("{v}");
    }
    let a = v.abs();
    if a != 0.0 && (a >= 1e5 || a < 1e-3) {
        return format!("{v:.2e}");
    }
    let s = format!("{v:.4}");
    let t = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if t == "-0" || t.is_empty() {
        "0".to_string()
    } else {
        t
    }
}

/// Renders a figure to an RGB buffer (640x480) including title, axis labels,
/// tick labels, legend and sgtitle text.
fn draw_heatmap_png(
    rgb: &mut [u8],
    hm: &Heatmap,
    cmap: &Cmap,
    clim: Option<(f64, f64)>,
    box_px: &[f64; 4],
) {
    let (x0, x1, y0, y1) = (box_px[0], box_px[1], box_px[2], box_px[3]);
    let cw = (x1 - x0) / hm.cols.max(1) as f64;
    let ch = (y1 - y0) / hm.rows.max(1) as f64;
    for r in 0..hm.rows {
        for c in 0..hm.cols {
            let v = hm.z[r * hm.cols + c];
            let Some(idx) = hm.color_index(v, clim) else {
                continue;
            };
            let col = cmap.lut[idx];
            let px0 = (x0 + c as f64 * cw).round() as i32;
            let px1 = (x0 + (c + 1) as f64 * cw).round() as i32;
            let py0 = (y0 + r as f64 * ch).round() as i32;
            let py1 = (y0 + (r + 1) as f64 * ch).round() as i32;
            fill_rect(rgb, px0, py0, px1 - 1, py1 - 1, (col[0], col[1], col[2]));
        }
    }
}

fn draw_colorbar_png(
    rgb: &mut [u8],
    layout: &mut TextLayout,
    hm: &Heatmap,
    cmap: &Cmap,
    clim: Option<(f64, f64)>,
    box_px: &[f64; 4],
) {
    let (x1, y0, y1) = (box_px[1], box_px[2], box_px[3]);
    let (lo, hi) = hm.clim_range(clim);
    let bx0 = x1 as i32 + 6;
    let bx1 = bx0 + 16;
    let (top, bottom) = (y0 as i32, y1 as i32);
    for i in 0..CMAP_LEVELS {
        let ys = top + (bottom - top) * i as i32 / CMAP_LEVELS as i32;
        let ye = top + (bottom - top) * (i + 1) as i32 / CMAP_LEVELS as i32;
        let col = cmap.lut[CMAP_LEVELS - 1 - i];
        fill_rect(rgb, bx0, ys, bx1 - 1, ye - 1, (col[0], col[1], col[2]));
    }
    for k in 0..5 {
        let frac = k as f64 / 4.0;
        let ty = (y1 - frac * (y1 - y0)).round() as i32;
        let val = lo + frac * (hi - lo);
        draw_line(rgb, bx1, ty, bx1 + 3, ty, (34, 34, 34));
        draw_text(
            rgb,
            layout,
            bx1 + 5,
            ty - 4,
            &format_tick(val),
            1,
            (34, 34, 34),
            TextAlign::Left,
        );
    }
}

fn point_in_polygon(poly: &[(f64, f64)], x: f64, y: f64) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if ((yi > y) != (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi) + xi) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn draw_polygons_png(rgb: &mut [u8], polys: &[PolyShape], data: &[f64; 4], box_px: &[f64; 4]) {
    for poly in polys {
        let n = poly.xs.len().min(poly.ys.len());
        if n == 0 {
            continue;
        }
        let pts: Vec<(i32, i32)> = (0..n)
            .map(|i| map_point(poly.xs[i], poly.ys[i], data, box_px))
            .collect();
        if let Some(f) = poly.face {
            let mut minx = i32::MAX;
            let mut maxx = i32::MIN;
            let mut miny = i32::MAX;
            let mut maxy = i32::MIN;
            for &(x, y) in &pts {
                minx = minx.min(x);
                maxx = maxx.max(x);
                miny = miny.min(y);
                maxy = maxy.max(y);
            }
            let minx = minx.max(0);
            let maxx = maxx.min(WIDTH as i32 - 1);
            let miny = miny.max(0);
            let maxy = maxy.min(HEIGHT as i32 - 1);
            let fp: Vec<(f64, f64)> = pts.iter().map(|&(x, y)| (x as f64, y as f64)).collect();
            if maxx >= minx && maxy >= miny {
                for y in miny..=maxy {
                    for x in minx..=maxx {
                        if point_in_polygon(&fp, x as f64 + 0.5, y as f64 + 0.5) {
                            put_pixel(rgb, x, y, (f[0], f[1], f[2]));
                        }
                    }
                }
            }
        }
        if let Some(e) = poly.edge {
            let ec = (e[0], e[1], e[2]);
            for i in 0..n {
                let a = pts[i];
                let b = pts[(i + 1) % n];
                draw_line(rgb, a.0, a.1, b.0, b.1, ec);
            }
        }
    }
}

fn draw_shapes_png(rgb: &mut [u8], shapes: &[RectShape], data: &[f64; 4], box_px: &[f64; 4]) {
    for sh in shapes {
        let (px0, py0) = map_point(sh.x, sh.y, data, box_px);
        let (px1, py1) = map_point(sh.x + sh.w, sh.y + sh.h, data, box_px);
        let (xa, xb) = (px0.min(px1), px0.max(px1));
        let (ya, yb) = (py0.min(py1), py0.max(py1));
        if sh.curvature[0] > 0.0 || sh.curvature[1] > 0.0 {
            let cx = (xa + xb) as f64 / 2.0;
            let cy = (ya + yb) as f64 / 2.0;
            let rx = ((xb - xa) as f64 / 2.0).max(1.0);
            let ry = ((yb - ya) as f64 / 2.0).max(1.0);
            for y in ya..=yb {
                for x in xa..=xb {
                    let dx = (x as f64 - cx) / rx;
                    let dy = (y as f64 - cy) / ry;
                    let d = dx * dx + dy * dy;
                    if d <= 1.0 {
                        if let Some(f) = sh.face {
                            put_pixel(rgb, x, y, (f[0], f[1], f[2]));
                        }
                        if let Some(e) = sh.edge {
                            if d > 0.7 {
                                put_pixel(rgb, x, y, (e[0], e[1], e[2]));
                            }
                        }
                    }
                }
            }
        } else {
            if let Some(f) = sh.face {
                fill_rect(rgb, xa, ya, xb, yb, (f[0], f[1], f[2]));
            }
            if let Some(e) = sh.edge {
                let ec = (e[0], e[1], e[2]);
                draw_line(rgb, xa, ya, xb, ya, ec);
                draw_line(rgb, xb, ya, xb, yb, ec);
                draw_line(rgb, xb, yb, xa, yb, ec);
                draw_line(rgb, xa, yb, xa, ya, ec);
            }
        }
    }
}

fn draw_texts_png(
    rgb: &mut [u8],
    layout: &mut TextLayout,
    texts: &[TextItem],
    data: &[f64; 4],
    box_px: &[f64; 4],
) {
    for t in texts {
        if !t.x.is_finite() || !t.y.is_finite() {
            continue;
        }
        let (px, py) = map_point(t.x, t.y, data, box_px);
        let scale = ((t.size / 8.0).round() as usize).max(1);
        draw_text(
            rgb,
            layout,
            px,
            py - 8 * scale as i32,
            &t.text,
            scale,
            (t.color[0], t.color[1], t.color[2]),
            TextAlign::Left,
        );
    }
}

fn draw_annotations_png(rgb: &mut [u8], layout: &mut TextLayout, anns: &[Annotation]) {
    let dark = (34, 34, 34);
    for a in anns {
        match a {
            Annotation::Textbox {
                x,
                y,
                w,
                h,
                text,
                size,
                color,
            } => {
                let x0 = (x * WIDTH as f64).round() as i32;
                let x1 = ((x + w) * WIDTH as f64).round() as i32;
                let y_top = ((1.0 - (y + h)) * HEIGHT as f64).round() as i32;
                let y_bot = ((1.0 - y) * HEIGHT as f64).round() as i32;
                draw_line(rgb, x0, y_top, x1, y_top, dark);
                draw_line(rgb, x1, y_top, x1, y_bot, dark);
                draw_line(rgb, x1, y_bot, x0, y_bot, dark);
                draw_line(rgb, x0, y_bot, x0, y_top, dark);
                let scale = ((size / 8.0).round() as usize).max(1);
                draw_text(
                    rgb,
                    layout,
                    x0 + 4,
                    y_top + 4,
                    text,
                    scale,
                    (color[0], color[1], color[2]),
                    TextAlign::Left,
                );
            }
            Annotation::TextArrow {
                x1,
                y1,
                x2,
                y2,
                text,
                size,
                color,
            } => {
                let p1 = (
                    (x1 * WIDTH as f64).round() as i32,
                    ((1.0 - y1) * HEIGHT as f64).round() as i32,
                );
                let p2 = (
                    (x2 * WIDTH as f64).round() as i32,
                    ((1.0 - y2) * HEIGHT as f64).round() as i32,
                );
                draw_line(rgb, p1.0, p1.1, p2.0, p2.1, (color[0], color[1], color[2]));
                let scale = ((size / 8.0).round() as usize).max(1);
                draw_text(
                    rgb,
                    layout,
                    p1.0 + 4,
                    p1.1 - 8 * scale as i32,
                    text,
                    scale,
                    (color[0], color[1], color[2]),
                    TextAlign::Left,
                );
            }
        }
    }
}

pub(crate) fn render_png_rgb(fig: &Figure) -> (usize, usize, Vec<u8>) {
    let mut rgb = vec![255u8; WIDTH * HEIGHT * 3];
    let mut layout = TextLayout::default();
    let dark = (34, 34, 34);
    let light = (221, 221, 221);
    let naxes = fig.axes.len().max(1);
    for idx in 0..naxes {
        let axes = &fig.axes[idx];
        let data = bounds(axes);
        let box_px = axes_box(fig, idx);
        let (x0, x1, y0, y1) = (
            box_px[0] as i32,
            box_px[1] as i32,
            box_px[2] as i32,
            box_px[3] as i32,
        );
        if axes.grid {
            for k in 1..5 {
                let x = (box_px[0] + (box_px[1] - box_px[0]) * k as f64 / 5.0).round() as i32;
                let y = (box_px[2] + (box_px[3] - box_px[2]) * k as f64 / 5.0).round() as i32;
                draw_line(&mut rgb, x, y0, x, y1, light);
                draw_line(&mut rgb, x0, y, x1, y, light);
            }
        }
        if let Some(hm) = &axes.heatmap {
            draw_heatmap_png(&mut rgb, hm, &axes.cmap, axes.clim, &box_px);
        }
        draw_line(&mut rgb, x0, y0, x1, y0, dark);
        draw_line(&mut rgb, x0, y0, x0, y1, dark);
        draw_line(&mut rgb, x0, y1, x1, y1, dark);
        draw_line(&mut rgb, x1, y0, x1, y1, dark);
        for line in &axes.lines {
            let mut run: Vec<(i32, i32)> = Vec::new();
            let mut all_pts: Vec<(i32, i32)> = Vec::new();
            for (&x, &y) in line.xs.iter().zip(line.ys.iter()) {
                if !x.is_finite() || !y.is_finite() {
                    if !run.is_empty() {
                        draw_styled_polyline(
                            &mut rgb,
                            &run,
                            line.color_rgb,
                            line.width,
                            line.style,
                        );
                    }
                    run.clear();
                    continue;
                }
                let p = map_point(x, y, &data, &box_px);
                run.push(p);
                all_pts.push(p);
            }
            if !run.is_empty() {
                draw_styled_polyline(&mut rgb, &run, line.color_rgb, line.width, line.style);
            }
            if line.marker != Marker::None {
                for &(sx, sy) in &all_pts {
                    draw_marker(
                        &mut rgb,
                        sx,
                        sy,
                        line.marker,
                        line.marker_size,
                        line.color_rgb,
                    );
                }
            }
        }
        for line3 in &axes.lines3d {
            let color = hex_color(PALETTE[line3.color % PALETTE.len()]);
            let mut prev: Option<(i32, i32)> = None;
            for &(x, y, z) in &line3.pts {
                if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                    prev = None;
                    continue;
                }
                let (u, v) = project3(x, y, z);
                let p = map_point(u, v, &data, &box_px);
                if let Some(q) = prev {
                    draw_line(&mut rgb, q.0, q.1, p.0, p.1, color);
                }
                prev = Some(p);
            }
        }
        for p in &axes.points {
            for (i, (&x, &y)) in p.xs.iter().zip(p.ys.iter()).enumerate() {
                if !x.is_finite() || !y.is_finite() {
                    continue;
                }
                let (sx, sy) = map_point(x, y, &data, &box_px);
                draw_marker(&mut rgb, sx, sy, p.marker, p.size_at(i), p.color_rgb);
            }
        }
        for b in &axes.bars {
            let color = hex_color(PALETTE[b.color % PALETTE.len()]);
            let w = b.bar_width();
            for (i, (&x, &h)) in b.xs.iter().zip(b.heights.iter()).enumerate() {
                let base = b.bottom_at(i);
                let top = base + h;
                if !x.is_finite() || !base.is_finite() || !top.is_finite() {
                    continue;
                }
                let (px0, _) = map_point(x - w / 2.0, 0.0, &data, &box_px);
                let (px1, _) = map_point(x + w / 2.0, 0.0, &data, &box_px);
                let (_, py0) = map_point(x, base, &data, &box_px);
                let (_, py1) = map_point(x, top, &data, &box_px);
                fill_rect(&mut rgb, px0, py0, px1, py1, color);
            }
        }
        draw_shapes_png(&mut rgb, &axes.shapes, &data, &box_px);
        draw_polygons_png(&mut rgb, &axes.polygons, &data, &box_px);
        draw_texts_png(&mut rgb, &mut layout, &axes.texts, &data, &box_px);
        if axes.show_colorbar {
            if let Some(hm) = &axes.heatmap {
                draw_colorbar_png(&mut rgb, &mut layout, hm, &axes.cmap, axes.clim, &box_px);
            }
        }
        // --- text: tick labels, title, axis labels, legend ---
        let heat_only = axes.heatmap.is_some()
            && axes.lines.is_empty()
            && axes.points.is_empty()
            && axes.bars.is_empty()
            && axes.lines3d.is_empty()
            && axes.polygons.is_empty();
        if heat_only {
            let hm = axes.heatmap.as_ref().unwrap();
            let nx = hm.cols.min(10);
            for k in 0..nx {
                let idx = if nx == 1 {
                    0
                } else {
                    (k as f64 * (hm.cols - 1) as f64 / (nx - 1) as f64).round() as usize
                };
                let xv = idx as f64 + 1.0;
                let frac = (xv - data[0]) / (data[1] - data[0]);
                let tx = (box_px[0] + frac * (box_px[1] - box_px[0])).round() as i32;
                draw_line(&mut rgb, tx, y1 + 1, tx, y1 + 4, dark);
                draw_text(
                    &mut rgb,
                    &mut layout,
                    tx,
                    y1 + 6,
                    &format_tick(xv),
                    1,
                    dark,
                    TextAlign::Center,
                );
            }
            let ny = hm.rows.min(10);
            for k in 0..ny {
                let idx = if ny == 1 {
                    0
                } else {
                    (k as f64 * (hm.rows - 1) as f64 / (ny - 1) as f64).round() as usize
                };
                let yv = idx as f64 + 1.0;
                let frac = (yv - data[2]) / (data[3] - data[2]);
                let ty = (box_px[3] - frac * (box_px[3] - box_px[2])).round() as i32;
                draw_line(&mut rgb, x0 - 4, ty, x0 - 1, ty, dark);
                draw_text(
                    &mut rgb,
                    &mut layout,
                    x0 - 6,
                    ty - 4,
                    &format_tick(yv),
                    1,
                    dark,
                    TextAlign::Right,
                );
            }
        } else {
            for k in 0..5 {
                let frac = k as f64 / 4.0;
                let tx = (box_px[0] + frac * (box_px[1] - box_px[0])).round() as i32;
                let xv = data[0] + frac * (data[1] - data[0]);
                draw_line(&mut rgb, tx, y1 + 1, tx, y1 + 4, dark);
                draw_text(
                    &mut rgb,
                    &mut layout,
                    tx,
                    y1 + 6,
                    &format_tick(xv),
                    1,
                    dark,
                    TextAlign::Center,
                );
                let ty = (box_px[3] - frac * (box_px[3] - box_px[2])).round() as i32;
                let yv = data[2] + frac * (data[3] - data[2]);
                draw_line(&mut rgb, x0 - 4, ty, x0 - 1, ty, dark);
                draw_text(
                    &mut rgb,
                    &mut layout,
                    x0 - 6,
                    ty - 4,
                    &format_tick(yv),
                    1,
                    dark,
                    TextAlign::Right,
                );
            }
        }
        let cx = ((box_px[0] + box_px[1]) / 2.0) as i32;
        if !axes.title.is_empty() {
            draw_text(
                &mut rgb,
                &mut layout,
                cx,
                y0 - 10 - 16,
                &axes.title,
                2,
                dark,
                TextAlign::Center,
            );
        }
        if !axes.xlabel.is_empty() {
            draw_text(
                &mut rgb,
                &mut layout,
                cx,
                y1 + 26,
                &axes.xlabel,
                1,
                dark,
                TextAlign::Center,
            );
        }
        if !axes.ylabel.is_empty() {
            let cy = ((box_px[2] + box_px[3]) / 2.0) as i32;
            let n = axes.ylabel.chars().count() as i32;
            let total_h = n * 6 - 1;
            let y_bottom = cy + total_h / 2;
            draw_text_vertical(&mut rgb, &mut layout, x0 - 14, y_bottom, &axes.ylabel, dark);
        }
        if !axes.legend.is_empty() {
            let max_chars = axes
                .legend
                .iter()
                .map(|l| l.chars().count())
                .max()
                .unwrap_or(0) as i32;
            let item_w = 18 + 6 * max_chars + 10;
            let item_h = 18;
            let lx0 = x1 - 8 - item_w;
            let ly0 = y0 + 8;
            for (i, label) in axes.legend.iter().enumerate() {
                let ty = ly0 + i as i32 * item_h;
                fill_rect(&mut rgb, lx0, ty, lx0 + item_w, ty + 16, (255, 255, 255));
                let (sr, sg, sb) = if i < axes.lines.len() {
                    (
                        axes.lines[i].color_rgb[0],
                        axes.lines[i].color_rgb[1],
                        axes.lines[i].color_rgb[2],
                    )
                } else {
                    hex_color(PALETTE[i % PALETTE.len()])
                };
                draw_line(
                    &mut rgb,
                    lx0 + 4,
                    ty + 8,
                    lx0 + 4 + 18,
                    ty + 8,
                    (sr, sg, sb),
                );
                draw_text(
                    &mut rgb,
                    &mut layout,
                    lx0 + 26,
                    ty + 4,
                    label,
                    1,
                    dark,
                    TextAlign::Left,
                );
            }
        }
    }
    draw_annotations_png(&mut rgb, &mut layout, &fig.annotations);
    if !fig.sgtitle.is_empty() {
        draw_text(
            &mut rgb,
            &mut layout,
            (WIDTH / 2) as i32,
            2,
            &fig.sgtitle,
            1,
            dark,
            TextAlign::Center,
        );
    }
    (WIDTH, HEIGHT, rgb)
}

fn render_png(fig: &Figure) -> Vec<u8> {
    let (w, h, rgb) = render_png_rgb(fig);
    png_encode(w, h, &rgb)
}

fn render_jpeg(fig: &Figure) -> Vec<u8> {
    use image::codecs::jpeg::JpegEncoder;
    let (w, h, rgb) = render_png_rgb(fig);
    let mut out = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut out, 90);
    encoder
        .encode(&rgb, w as u32, h as u32, image::ColorType::Rgb8.into())
        .expect("jpeg encoding a generated RGB buffer cannot fail");
    out
}

fn render_tiff(fig: &Figure) -> Vec<u8> {
    use image::{ImageEncoder, codecs::tiff::TiffEncoder};
    let (w, h, rgb) = render_png_rgb(fig);
    let mut out = std::io::Cursor::new(Vec::new());
    TiffEncoder::new(&mut out)
        .write_image(&rgb, w as u32, h as u32, image::ColorType::Rgb8.into())
        .expect("tiff encoding a generated RGB buffer cannot fail");
    out.into_inner()
}

/// Escapes a pure-ASCII string for a PDF literal string. Non-ASCII strings are
/// rendered as vector outlines instead (see `font::text_pdf_paths`), so this
/// function must never see them.
fn pdf_escape(text: &str) -> String {
    debug_assert!(text.is_ascii(), "pdf_escape only handles ASCII text");
    let mut out = String::new();
    for ch in text.chars() {
        match ch {
            '(' | ')' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            c => out.push(c),
        }
    }
    out
}

fn pdf_rgb(color: &str) -> String {
    let (r, g, b) = hex_color(color);
    format!(
        "{:.3} {:.3} {:.3}",
        r as f64 / 255.0,
        g as f64 / 255.0,
        b as f64 / 255.0
    )
}

/// Minimal self-authored PDF 1.4 writer (one 640x480 page, Helvetica text).
fn pdf_rgb3(c: [u8; 3]) -> String {
    format!(
        "{:.3} {:.3} {:.3}",
        c[0] as f64 / 255.0,
        c[1] as f64 / 255.0,
        c[2] as f64 / 255.0
    )
}

fn pdf_ellipse_path(c: &mut String, cx: f64, cy: f64, rx: f64, ry: f64) {
    const K: f64 = 0.552_284_749_8;
    let kx = rx * K;
    let ky = ry * K;
    c.push_str(&format!("{:.2} {:.2} m\n", cx + rx, cy));
    c.push_str(&format!(
        "{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n",
        cx + rx,
        cy + ky,
        cx + kx,
        cy + ry,
        cx,
        cy + ry
    ));
    c.push_str(&format!(
        "{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n",
        cx - kx,
        cy + ry,
        cx - rx,
        cy + ky,
        cx - rx,
        cy
    ));
    c.push_str(&format!(
        "{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n",
        cx - rx,
        cy - ky,
        cx - kx,
        cy - ry,
        cx,
        cy - ry
    ));
    c.push_str(&format!(
        "{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n",
        cx + kx,
        cy - ry,
        cx + rx,
        cy - ky,
        cx + rx,
        cy
    ));
    c.push_str("h\n");
}

fn pdf_content(fig: &Figure) -> String {
    let h = HEIGHT as f64;
    let mut c = String::new();
    c.push_str("1 1 1 rg 0 0 640 480 re f\n");
    let naxes = fig.axes.len().max(1);
    for idx in 0..naxes {
        let axes = &fig.axes[idx];
        let data = bounds(axes);
        let box_px = axes_box(fig, idx);
        let (x0, x1, y0, y1) = (box_px[0], box_px[1], box_px[2], box_px[3]);
        c.push_str(&format!("{} RG 1 w\n", pdf_rgb("#222222")));
        c.push_str(&format!("{} {} {} {} re S\n", x0, h - y1, x1 - x0, y1 - y0));
        if axes.grid {
            c.push_str(&format!("{} RG\n", pdf_rgb("#dddddd")));
            for k in 1..5 {
                let x = x0 + (x1 - x0) * k as f64 / 5.0;
                let y = y0 + (y1 - y0) * k as f64 / 5.0;
                c.push_str(&format!(
                    "{x:.2} {:.2} m {x:.2} {:.2} l S\n",
                    h - y0,
                    h - y1
                ));
                c.push_str(&format!(
                    "{x0:.2} {:.2} m {x1:.2} {:.2} l S\n",
                    h - y,
                    h - y
                ));
            }
        }
        // 2D lines (styled: colour, width, dash pattern, markers)
        for line in &axes.lines {
            let col = line.color_rgb;
            let dash = match line.style.dash_pattern() {
                Some(pat) => {
                    let parts: Vec<String> = pat.iter().map(|v| format!("{v:.0}")).collect();
                    format!("[{}] 0 d\n", parts.join(" "))
                }
                None => "[] 0 d\n".to_string(),
            };
            c.push_str(&format!(
                "{:.3} {:.3} {:.3} RG {:.1} w\n{dash}",
                col[0] as f64 / 255.0,
                col[1] as f64 / 255.0,
                col[2] as f64 / 255.0,
                line.width
            ));
            let mut started = false;
            let mut pts_pdf: Vec<(i32, i32)> = Vec::new();
            for (&x, &y) in line.xs.iter().zip(line.ys.iter()) {
                if !x.is_finite() || !y.is_finite() {
                    continue;
                }
                let (sx, sy) = map_point(x, y, &data, &box_px);
                pts_pdf.push((sx, sy));
                if started {
                    c.push_str(&format!("{sx} {:.2} l\n", h - sy as f64));
                } else {
                    c.push_str(&format!("{sx} {:.2} m\n", h - sy as f64));
                    started = true;
                }
            }
            if started {
                c.push_str("S\n");
            }
            c.push_str("[] 0 d\n");
            if line.marker != Marker::None {
                let mr = (line.marker_size / 2.0).round().max(1.0);
                for &(sx, sy) in &pts_pdf {
                    c.push_str(&format!(
                        "{:.3} {:.3} {:.3} rg\n{:.2} {:.2} {:.2} {:.2} re f\n",
                        col[0] as f64 / 255.0,
                        col[1] as f64 / 255.0,
                        col[2] as f64 / 255.0,
                        sx as f64 - mr,
                        h - sy as f64 - mr,
                        2.0 * mr,
                        2.0 * mr
                    ));
                }
            }
        }
        // 3D lines (projected)
        for line3 in &axes.lines3d {
            c.push_str(&format!(
                "{} RG 2 w\n",
                pdf_rgb(PALETTE[line3.color % PALETTE.len()])
            ));
            let mut started = false;
            for &(x, y, z) in &line3.pts {
                if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                    continue;
                }
                let (u, v) = project3(x, y, z);
                let (sx, sy) = map_point(u, v, &data, &box_px);
                if started {
                    c.push_str(&format!("{sx} {:.2} l\n", h - sy as f64));
                } else {
                    c.push_str(&format!("{sx} {:.2} m\n", h - sy as f64));
                    started = true;
                }
            }
            if started {
                c.push_str("S\n");
            }
        }
        // scatter points as small filled squares
        for pt in &axes.points {
            let pc = pt.color_rgb;
            let color = format!(
                "{:.3} {:.3} {:.3}",
                pc[0] as f64 / 255.0,
                pc[1] as f64 / 255.0,
                pc[2] as f64 / 255.0
            );
            c.push_str(&format!("{color} rg\n"));
            for (i, (&x, &y)) in pt.xs.iter().zip(pt.ys.iter()).enumerate() {
                if !x.is_finite() || !y.is_finite() {
                    continue;
                }
                let (sx, sy) = map_point(x, y, &data, &box_px);
                let r = 2.0 * (pt.size_at(i) / 6.0).max(0.01).sqrt();
                c.push_str(&format!(
                    "{} {} {} {} re f\n",
                    sx as f64 - r,
                    h - sy as f64 - r,
                    2.0 * r,
                    2.0 * r
                ));
            }
        }
        // bars
        for b in &axes.bars {
            let color = pdf_rgb(PALETTE[b.color % PALETTE.len()]);
            c.push_str(&format!("{color} rg\n"));
            let w = b.bar_width();
            for (i, (&x, &hval)) in b.xs.iter().zip(b.heights.iter()).enumerate() {
                let base = b.bottom_at(i);
                let top_val = base + hval;
                if !x.is_finite() || !base.is_finite() || !top_val.is_finite() {
                    continue;
                }
                let (px0, _) = map_point(x - w / 2.0, 0.0, &data, &box_px);
                let (px1, _) = map_point(x + w / 2.0, 0.0, &data, &box_px);
                let (_, py0) = map_point(x, base, &data, &box_px);
                let (_, py1) = map_point(x, top_val, &data, &box_px);
                let top = py0.min(py1) as f64;
                let height = (py1 - py0).abs() as f64;
                c.push_str(&format!(
                    "{} {:.2} {} {:.2} re f\n",
                    px0.min(px1),
                    h - top - height,
                    (px1 - px0).abs(),
                    height
                ));
            }
        }
        if let Some(hm) = &axes.heatmap {
            let cw = (x1 - x0) / hm.cols.max(1) as f64;
            let ch = (y1 - y0) / hm.rows.max(1) as f64;
            for r in 0..hm.rows {
                for ci in 0..hm.cols {
                    let v = hm.z[r * hm.cols + ci];
                    let Some(idx) = hm.color_index(v, axes.clim) else {
                        continue;
                    };
                    let col = axes.cmap.lut[idx];
                    let rx = x0 + ci as f64 * cw;
                    let ry = h - (y0 + (r + 1) as f64 * ch);
                    c.push_str(&format!(
                        "{:.3} {:.3} {:.3} rg\n{:.2} {:.2} {:.2} {:.2} re f\n",
                        col[0] as f64 / 255.0,
                        col[1] as f64 / 255.0,
                        col[2] as f64 / 255.0,
                        rx,
                        ry,
                        cw,
                        ch
                    ));
                }
            }
            if axes.show_colorbar {
                let bx = x1 + 6.0;
                for i in 0..CMAP_LEVELS {
                    let ys = y0 + (y1 - y0) * i as f64 / CMAP_LEVELS as f64;
                    let ye = y0 + (y1 - y0) * (i + 1) as f64 / CMAP_LEVELS as f64;
                    let col = axes.cmap.lut[CMAP_LEVELS - 1 - i];
                    c.push_str(&format!(
                        "{:.3} {:.3} {:.3} rg\n{:.2} {:.2} 16.00 {:.2} re f\n",
                        col[0] as f64 / 255.0,
                        col[1] as f64 / 255.0,
                        col[2] as f64 / 255.0,
                        bx,
                        h - ye,
                        (ye - ys).max(0.5)
                    ));
                }
            }
        }
        for sh in &axes.shapes {
            let (px0, py0) = map_point(sh.x, sh.y, &data, &box_px);
            let (px1, py1) = map_point(sh.x + sh.w, sh.y + sh.h, &data, &box_px);
            let (xa, xb) = (px0.min(px1) as f64, px0.max(px1) as f64);
            let (ya, yb) = (py0.min(py1) as f64, py0.max(py1) as f64);
            let ry0 = h - yb;
            let rw = xb - xa;
            let rh = yb - ya;
            let ellipse = sh.curvature[0] > 0.0 || sh.curvature[1] > 0.0;
            if let Some(f) = sh.face {
                c.push_str(&format!("{} rg\n", pdf_rgb3(f)));
                if ellipse {
                    pdf_ellipse_path(&mut c, xa + rw / 2.0, ry0 + rh / 2.0, rw / 2.0, rh / 2.0);
                    c.push_str("f\n");
                } else {
                    c.push_str(&format!("{xa:.2} {ry0:.2} {rw:.2} {rh:.2} re f\n"));
                }
            }
            if let Some(e) = sh.edge {
                c.push_str(&format!("{} RG 1 w\n", pdf_rgb3(e)));
                if ellipse {
                    pdf_ellipse_path(&mut c, xa + rw / 2.0, ry0 + rh / 2.0, rw / 2.0, rh / 2.0);
                    c.push_str("S\n");
                } else {
                    c.push_str(&format!("{xa:.2} {ry0:.2} {rw:.2} {rh:.2} re S\n"));
                }
            }
        }
        for poly in &axes.polygons {
            let n = poly.xs.len().min(poly.ys.len());
            if n == 0 {
                continue;
            }
            let pts: Vec<(i32, i32)> = (0..n)
                .map(|i| map_point(poly.xs[i], poly.ys[i], &data, &box_px))
                .collect();
            if let Some(f) = poly.face {
                c.push_str(&format!("{} rg\n", pdf_rgb3(f)));
                for (i, &(sx, sy)) in pts.iter().enumerate() {
                    let op = if i == 0 { "m" } else { "l" };
                    c.push_str(&format!("{sx} {:.2} {op}\n", h - sy as f64));
                }
                c.push_str("h f\n");
            }
            if let Some(e) = poly.edge {
                c.push_str(&format!("{} RG 1 w\n", pdf_rgb3(e)));
                for (i, &(sx, sy)) in pts.iter().enumerate() {
                    let op = if i == 0 { "m" } else { "l" };
                    c.push_str(&format!("{sx} {:.2} {op}\n", h - sy as f64));
                }
                c.push_str("h S\n");
            }
        }
        for t in &axes.texts {
            if !t.x.is_finite() || !t.y.is_finite() {
                continue;
            }
            let (px, py) = map_point(t.x, t.y, &data, &box_px);
            let pyf = h - py as f64;
            let col = t.color;
            if t.text.is_ascii() {
                c.push_str(&format!(
                    "{:.3} {:.3} {:.3} rg BT /F1 {:.0} Tf {:.1} {:.1} Td ({}) Tj ET\n",
                    col[0] as f64 / 255.0,
                    col[1] as f64 / 255.0,
                    col[2] as f64 / 255.0,
                    t.size,
                    px as f64,
                    pyf,
                    pdf_escape(&t.text)
                ));
            } else {
                let face = crate::font::system_face();
                c.push_str(&crate::font::text_pdf_paths(
                    face.as_deref(),
                    &t.text,
                    t.size,
                    px as f64,
                    pyf,
                ));
            }
        }
        // text: title, labels
        let text_at = |c: &mut String, size: usize, x: f64, y: f64, body: &str| {
            if body.is_empty() {
                return;
            }
            if body.is_ascii() {
                c.push_str(&format!(
                    "0 0 0 rg BT /F1 {size} Tf {x:.1} {y:.1} Td ({}) Tj ET\n",
                    pdf_escape(body)
                ));
            } else {
                // Non-ASCII strings become vector outlines (no '?' ever).
                let face = crate::font::system_face();
                let ops = crate::font::text_pdf_paths(face.as_deref(), body, size as f64, x, y);
                c.push_str(&ops);
            }
        };
        let cx = (x0 + x1) / 2.0;
        text_at(
            &mut c,
            16,
            cx - 20.0,
            h - (y0 - 6.0).max(12.0) + 4.0,
            &axes.title,
        );
        text_at(
            &mut c,
            13,
            cx - 10.0,
            (h - (y1 + 16.0)).max(4.0),
            &axes.xlabel,
        );
        text_at(
            &mut c,
            13,
            (x0 - 32.0).max(10.0),
            h - (y0 + y1) / 2.0,
            &axes.ylabel,
        );
        for (i, label) in axes.legend.iter().enumerate() {
            text_at(
                &mut c,
                12,
                x0 + 6.0,
                h - (y0 + 16.0 + 14.0 * i as f64) + 4.0,
                label,
            );
        }
        if !fig.sgtitle.is_empty() {
            text_at(&mut c, 15, 280.0, h - 16.0 + 4.0, &fig.sgtitle);
        }
    }

    for a in &fig.annotations {
        match a {
            Annotation::Textbox {
                x,
                y,
                w,
                h: hh,
                text,
                size,
                ..
            } => {
                let x0 = x * WIDTH as f64;
                let x1 = (x + w) * WIDTH as f64;
                let ybot = (1.0 - (y + hh)) * HEIGHT as f64;
                let height = hh * HEIGHT as f64;
                c.push_str(&format!(
                    "0.13 0.13 0.13 RG 1 w\n{x0:.2} {ybot:.2} {:.2} {height:.2} re S\n",
                    x1 - x0
                ));
                if !text.is_empty() {
                    if text.is_ascii() {
                        c.push_str(&format!(
                            "0 0 0 rg BT /F1 {size:.0} Tf {:.1} {:.1} Td ({}) Tj ET\n",
                            x0 + 4.0,
                            ybot + height - size - 2.0,
                            pdf_escape(text)
                        ));
                    } else {
                        let face = crate::font::system_face();
                        c.push_str(&crate::font::text_pdf_paths(
                            face.as_deref(),
                            text,
                            *size,
                            x0 + 4.0,
                            ybot + height - size - 2.0,
                        ));
                    }
                }
            }
            Annotation::TextArrow {
                x1,
                y1,
                x2,
                y2,
                text,
                size,
                ..
            } => {
                let p1x = x1 * WIDTH as f64;
                let p1y = y1 * HEIGHT as f64;
                let p2x = x2 * WIDTH as f64;
                let p2y = y2 * HEIGHT as f64;
                c.push_str(&format!(
                    "0.13 0.13 0.13 RG 1 w\n{p1x:.2} {p1y:.2} m {p2x:.2} {p2y:.2} l S\n"
                ));
                if !text.is_empty() && text.is_ascii() {
                    c.push_str(&format!(
                        "0 0 0 rg BT /F1 {size:.0} Tf {:.1} {:.1} Td ({}) Tj ET\n",
                        p1x + 4.0,
                        p1y - 4.0,
                        pdf_escape(text)
                    ));
                }
            }
        }
    }
    c
}

fn render_pdf(fig: &Figure) -> Vec<u8> {
    let c = pdf_content(fig);
    let objects: Vec<String> = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 640 480] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_string(),
        format!("<< /Length {} >>\nstream\n{}\nendstream", c.len(), c),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
    ];
    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets: Vec<usize> = Vec::new();
    for (i, obj) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.push_str(&format!("{} 0 obj\n{}\nendobj\n", i + 1, obj));
    }
    let xref = pdf.len();
    pdf.push_str(&format!(
        "xref\n0 {}\n0000000000 65535 f \n",
        objects.len() + 1
    ));
    for off in &offsets {
        pdf.push_str(&format!("{off:010} 00000 n \n"));
    }
    pdf.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    ));
    pdf.into_bytes()
}

fn render_eps(fig: &Figure) -> Vec<u8> {
    let content = pdf_content(fig);
    let mut out = String::new();
    out.push_str("%!PS-Adobe-3.0 EPSF-3.0\n");
    out.push_str(&format!("%%BoundingBox: 0 0 {} {}\n", WIDTH, HEIGHT));
    out.push_str("%%Creator: Adytum\n");
    out.push_str("%%EndComments\n");
    out.push_str(&content);
    out.push_str("showpage\n%%EOF\n");
    out.into_bytes()
}

/// Snapshot of a figure as a nested struct, used for `.fig` files.
fn figure_snapshot_value(fig: &Figure) -> Value {
    use adytum_core::{CharArray, Dims, NumericArray, StructArray};
    let row = |v: &[f64]| -> Value {
        Value::Double(NumericArray::from_column_major(
            Dims::matrix(1, v.len()),
            v.to_vec(),
        ))
    };
    // Builds a struct array from per-element field vectors (element-major data).
    let struct_array = |names: &[&str], elems: Vec<Vec<Value>>| -> Value {
        let dims = Dims::matrix(1, elems.len());
        let mut data = Vec::with_capacity(elems.len() * names.len());
        for e in &elems {
            data.extend(e.iter().cloned());
        }
        Value::Struct(StructArray::from_column_major(
            dims,
            names.iter().map(|s| s.to_string()).collect(),
            data,
        ))
    };
    let mut axes_elems: Vec<Vec<Value>> = Vec::new();
    for ax in &fig.axes {
        let mut line_elems: Vec<Vec<Value>> = Vec::new();
        for l in &ax.lines {
            let style = match l.style {
                LineStyle::Solid => "-",
                LineStyle::Dashed => "--",
                LineStyle::Dotted => ":",
                LineStyle::DashDot => "-.",
            };
            let marker = match l.marker {
                Marker::None => "none",
                Marker::Circle => "o",
                Marker::Square => "s",
                Marker::Diamond => "d",
                Marker::Plus => "+",
            };
            line_elems.push(vec![
                Value::Char(CharArray::row("line")),
                row(&l.xs),
                row(&l.ys),
                rgb_value(l.color_rgb),
                Value::scalar(l.width),
                Value::Char(CharArray::row(style)),
                Value::Char(CharArray::row(marker)),
                Value::scalar(l.marker_size),
                Value::Char(CharArray::row(&l.tag)),
            ]);
        }
        let lines = if line_elems.is_empty() {
            Value::Struct(StructArray::from_column_major(
                Dims::matrix(1, 0),
                vec![
                    "Type".to_string(),
                    "XData".to_string(),
                    "YData".to_string(),
                    "Color".to_string(),
                    "LineWidth".to_string(),
                    "LineStyle".to_string(),
                    "Marker".to_string(),
                    "MarkerSize".to_string(),
                    "Tag".to_string(),
                ],
                Vec::new(),
            ))
        } else {
            struct_array(
                &[
                    "Type",
                    "XData",
                    "YData",
                    "Color",
                    "LineWidth",
                    "LineStyle",
                    "Marker",
                    "MarkerSize",
                    "Tag",
                ],
                line_elems,
            )
        };
        axes_elems.push(vec![
            Value::Char(CharArray::row("axes")),
            Value::Char(CharArray::row(&ax.title)),
            Value::Char(CharArray::row(&ax.xlabel)),
            Value::Char(CharArray::row(&ax.ylabel)),
            match ax.xlim {
                Some((a, b)) => row(&[a, b]),
                None => Value::empty_double(),
            },
            match ax.ylim {
                Some((a, b)) => row(&[a, b]),
                None => Value::empty_double(),
            },
            lines,
        ]);
    }
    let axes = if axes_elems.is_empty() {
        Value::empty_double()
    } else {
        struct_array(
            &["Type", "Title", "XLabel", "YLabel", "XLim", "YLim", "Lines"],
            axes_elems,
        )
    };
    Value::Struct(StructArray::from_column_major(
        Dims::scalar(),
        vec![
            "Type".to_string(),
            "Name".to_string(),
            "Color".to_string(),
            "Position".to_string(),
            "Hold".to_string(),
            "Axes".to_string(),
        ],
        vec![
            Value::Char(CharArray::row("figure")),
            Value::Char(CharArray::row(&fig.name)),
            row(&fig.color),
            row(&fig.position),
            Value::logical_scalar(fig.hold),
            axes,
        ],
    ))
}

#[derive(Clone, Copy)]
enum Format {
    Png,
    Svg,
    Pdf,
    Eps,
    Jpeg,
    Tiff,
}

fn format_of(path: &str) -> Result<Format, AdytumError> {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".png") {
        Ok(Format::Png)
    } else if lower.ends_with(".svg") {
        Ok(Format::Svg)
    } else if lower.ends_with(".pdf") {
        Ok(Format::Pdf)
    } else if lower.ends_with(".eps") {
        Ok(Format::Eps)
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        Ok(Format::Jpeg)
    } else if lower.ends_with(".tif") || lower.ends_with(".tiff") {
        Ok(Format::Tiff)
    } else {
        Err(rt_error(
            "Adytum:Unsupported",
            "saveas: expected a .png, .svg, .pdf, .eps, .jpg or .tif filename",
        ))
    }
}

/// Builtin `getframe(gcf)`: current figure rendered as a struct with
/// `cdata` (uint8 h x w x 3 RGB, row-major top-down like PNG) and an empty
/// `colormap` (truecolor image; no colormap entries).
pub fn getframe(args: &[Value]) -> R {
    let _ = args;
    let mut st = state().lock().unwrap();
    ensure_figure(&mut st);
    let cur = st.current;
    let fig = st
        .figures
        .iter()
        .find(|(i, _)| *i == cur)
        .map(|(_, f)| f)
        .ok_or_else(|| rt_error("Adytum:InvalidArgument", "getframe: no current figure"))?;
    let (w, h, rgb) = render_png_rgb(fig);
    let data: Vec<i64> = rgb.iter().map(|&b| b as i64).collect();
    let cdata = Value::Int(adytum_core::IntArray::from_column_major_saturating(
        adytum_core::IntKind::U8,
        adytum_core::Dims::new(vec![h, w, 3]),
        data,
    ));
    let cmap = Value::Double(adytum_core::NumericArray::from_column_major(
        adytum_core::Dims::new(vec![0, 0]),
        Vec::new(),
    ));
    Ok(Value::Struct(adytum_core::StructArray::from_column_major(
        adytum_core::Dims::scalar(),
        vec!["cdata".to_string(), "colormap".to_string()],
        vec![cdata, cmap],
    )))
}

/// Builtin `saveas` / `print`: saves the figure to `.svg` or `.png`.
pub fn saveas(args: &[Value]) -> R {
    let mut device: Option<String> = None;
    let path_arg = args.iter().rev().find_map(|v| {
        let text = match v {
            Value::Char(a) => Some(a.as_string()),
            Value::String(a) => Some(a.data().first().cloned().unwrap_or_default()),
            _ => None,
        }?;
        if let Some(dev) = text.strip_prefix("-d") {
            if device.is_none() {
                device = Some(dev.to_ascii_lowercase());
            }
            None
        } else if text.starts_with('-') {
            None
        } else {
            Some(text)
        }
    });
    let path = path_arg.ok_or_else(|| {
        rt_error(
            "Adytum:InvalidArgument",
            "saveas: expected a filename ending in .png or .svg",
        )
    })?;
    let device_ext = match device.as_deref() {
        Some("png") => Some(".png"),
        Some("svg") => Some(".svg"),
        Some("pdf") => Some(".pdf"),
        Some("eps") | Some("epsc") | Some("eps2") => Some(".eps"),
        Some("jpeg") | Some("jpg") => Some(".jpg"),
        Some("tiff") | Some("tif") => Some(".tif"),
        _ => None,
    };
    // MATLAB `print('base','-dpng')` appends the device extension when the
    // filename has none; `saveas('base','-dpng')` follows the same rule.
    let path = if let Some(ext) = device_ext {
        if std::path::Path::new(&path).extension().is_none() {
            format!("{path}{ext}")
        } else {
            path
        }
    } else {
        path
    };
    // `.fig` files are MAT Level-5 containers holding a `hgS_070000`
    // figure-snapshot struct (Adytum's own documented layout).
    if path.to_ascii_lowercase().ends_with(".fig") && device.is_none() {
        let snapshot = {
            let st = state().lock().unwrap();
            st.figures
                .iter()
                .find(|(i, _)| *i == st.current)
                .map(|(_, f)| f.clone())
                .unwrap_or_else(Figure::new)
        };
        let value = figure_snapshot_value(&snapshot);
        adytum_mat::write_mat(
            std::path::Path::new(&path),
            &[("hgS_070000".to_string(), value)],
        )
        .map_err(|e| {
            rt_error(
                "Adytum:FileWrite",
                format!("saveas: cannot write {path}: {e}"),
            )
        })?;
        return Ok(Value::empty_double());
    }
    let fmt = match device.as_deref() {
        Some("eps") | Some("epsc") | Some("eps2") => Format::Eps,
        Some("png") => Format::Png,
        Some("svg") => Format::Svg,
        Some("pdf") => Format::Pdf,
        Some("jpeg") | Some("jpg") => Format::Jpeg,
        Some("tiff") | Some("tif") => Format::Tiff,
        _ => format_of(&path)?,
    };
    let snapshot = {
        let st = state().lock().unwrap();
        st.figures
            .iter()
            .find(|(i, _)| *i == st.current)
            .map(|(_, f)| f.clone())
            .unwrap_or_else(Figure::new)
    };
    let bytes = match fmt {
        Format::Png => render_png(&snapshot),
        Format::Svg => render_svg(&snapshot).into_bytes(),
        Format::Pdf => render_pdf(&snapshot),
        Format::Eps => render_eps(&snapshot),
        Format::Jpeg => render_jpeg(&snapshot),
        Format::Tiff => render_tiff(&snapshot),
    };
    std::fs::write(&path, &bytes).map_err(|e| {
        rt_error(
            "Adytum:FileWrite",
            format!("saveas: cannot write {path}: {e}"),
        )
    })?;
    Ok(Value::empty_double())
}

/// Builds a minimal graphics-object handle struct with a Type field.
fn graphics_handle(kind: &str) -> Value {
    Value::Struct(adytum_core::StructArray::from_column_major(
        adytum_core::Dims::scalar(),
        vec!["Type".to_string()],
        vec![Value::Char(adytum_core::CharArray::row(kind))],
    ))
}

fn graphics_handle_id(kind: &str, id: f64) -> Value {
    Value::Struct(adytum_core::StructArray::from_column_major(
        adytum_core::Dims::scalar(),
        vec!["Type".to_string(), "Id".to_string()],
        vec![
            Value::Char(adytum_core::CharArray::row(kind)),
            Value::scalar(id),
        ],
    ))
}

fn handle_id(v: &Value) -> Option<f64> {
    let Value::Struct(st) = v else {
        return None;
    };
    let slot = st.slot_of("Id")?;
    st.data().get(slot).and_then(Value::as_f64)
}

fn is_axes_handle(v: &Value) -> bool {
    matches!(v, Value::Struct(st)
        if st.slot_of("Type").and_then(|i| st.data().get(i)).map(text_of).as_deref() == Some("axes"))
}

/// Selects the figure/axes referenced by an axes handle struct.
fn select_axes_from_handle(st: &mut State, v: &Value) -> bool {
    if !is_axes_handle(v) {
        return false;
    }
    let Some(id) = handle_id(v) else {
        return false;
    };
    if id < 1.0 || id.fract() != 0.0 {
        return false;
    }
    let raw = (id as usize) - 1;
    let fig_id = raw / 1000;
    let ax_idx = raw % 1000;
    if st.figures.iter().any(|(i, _)| *i == fig_id) {
        st.current = fig_id;
        if let Some((_, fig)) = st.figures.iter_mut().find(|(i, _)| *i == fig_id) {
            if ax_idx < fig.axes.len() {
                fig.current = ax_idx;
            }
        }
        return true;
    }
    false
}

fn text_handle_value(text: &str) -> Value {
    text_handle_role(text, "")
}

/// Text handle for an axes title/label; `role` is "Title", "XLabel", "YLabel"
/// or "ZLabel" (empty for a plain text object).
fn text_handle_role(text: &str, role: &str) -> Value {
    let mut names = vec!["Type".to_string(), "Id".to_string(), "String".to_string()];
    let mut data = vec![
        Value::Char(adytum_core::CharArray::row("text")),
        Value::scalar(1.0),
        Value::Char(adytum_core::CharArray::row(text)),
    ];
    if !role.is_empty() {
        names.push("Role".to_string());
        data.push(Value::Char(adytum_core::CharArray::row(role)));
    }
    Value::Struct(adytum_core::StructArray::from_column_major(
        adytum_core::Dims::scalar(),
        names,
        data,
    ))
}

/// The Role field of a text handle, if present.
fn text_handle_role_of(v: &Value) -> Option<String> {
    let Value::Struct(st) = v else {
        return None;
    };
    let slot = st.slot_of("Role")?;
    st.data().get(slot).map(text_of)
}

fn axes_handle_value(fig_id: usize, ax_id: usize) -> Value {
    Value::Struct(adytum_core::StructArray::from_column_major(
        adytum_core::Dims::scalar(),
        vec!["Type".to_string(), "Id".to_string()],
        vec![
            Value::Char(adytum_core::CharArray::row("axes")),
            Value::scalar((fig_id as f64) * 1000.0 + (ax_id as f64) + 1.0),
        ],
    ))
}

fn children_value(ax: &Axes) -> Value {
    let mut data = Vec::new();
    let mut n = 0usize;
    // MATLAB lists children newest-first.
    for i in (0..ax.lines.len()).rev() {
        data.push(Value::Char(adytum_core::CharArray::row("line")));
        data.push(Value::scalar((i + 1) as f64));
        n += 1;
    }
    for i in (0..ax.points.len()).rev() {
        data.push(Value::Char(adytum_core::CharArray::row("scatter")));
        data.push(Value::scalar((i + 1) as f64));
        n += 1;
    }
    for i in (0..ax.bars.len()).rev() {
        data.push(Value::Char(adytum_core::CharArray::row("bar")));
        data.push(Value::scalar((i + 1) as f64));
        n += 1;
    }
    for i in (0..ax.lines3d.len()).rev() {
        data.push(Value::Char(adytum_core::CharArray::row("line")));
        data.push(Value::scalar((i + 1) as f64));
        n += 1;
    }
    for i in (0..ax.texts.len()).rev() {
        data.push(Value::Char(adytum_core::CharArray::row("text")));
        data.push(Value::scalar((i + 1) as f64));
        n += 1;
    }
    Value::Struct(adytum_core::StructArray::from_column_major(
        adytum_core::Dims::matrix(n, 1),
        vec!["Type".to_string(), "Id".to_string()],
        data,
    ))
}

/// Deletes a graphics object or closes a figure by handle.
pub fn delete_handle(v: &Value) -> Result<(), AdytumError> {
    let mut st = state().lock().unwrap();
    if let Some(id) = v.as_f64() {
        if id >= 1.0 && id.fract() == 0.0 {
            let fid = id as usize;
            st.figures.retain(|(i, _)| *i != fid);
            if st.current == fid {
                st.current = st.figures.first().map(|(i, _)| *i).unwrap_or(0);
            }
        }
        return Ok(());
    }
    if let Value::Struct(s) = v {
        let ty = s
            .slot_of("Type")
            .and_then(|i| s.data().get(i))
            .map(text_of)
            .unwrap_or_default()
            .to_ascii_lowercase();
        let id = handle_id(v).unwrap_or(0.0);
        st.deleted_handles.push((ty.clone(), id));
        if ty == "line" || ty == "scatter" || ty == "bar" {
            if let Some(fig) = current_figure_mut(&mut st) {
                let ax = fig.cur_mut();
                let idx_of = |len: usize| {
                    if id >= 1.0 && (id as usize) <= len {
                        Some(id as usize - 1)
                    } else if len > 0 {
                        Some(len - 1)
                    } else {
                        None
                    }
                };
                match ty.as_str() {
                    "line" => {
                        if let Some(i) = idx_of(ax.lines.len()) {
                            ax.lines.remove(i);
                        }
                    }
                    "scatter" => {
                        if let Some(i) = idx_of(ax.points.len()) {
                            ax.points.remove(i);
                        }
                    }
                    _ => {
                        if let Some(i) = idx_of(ax.bars.len()) {
                            ax.bars.remove(i);
                        }
                    }
                }
            }
        }
        return Ok(());
    }
    Ok(())
}

/// True for graphics handle structs returned by plot/legend/gca/etc.
pub fn is_graphics_value(v: &Value) -> bool {
    let Value::Struct(st) = v else {
        return false;
    };
    let Some(slot) = st.slot_of("Type") else {
        return false;
    };
    let Some(Value::Char(c)) = st.data().get(slot) else {
        return false;
    };
    let ty = c.as_string().to_ascii_lowercase();
    if !matches!(
        ty.as_str(),
        "line"
            | "legend"
            | "axes"
            | "figure"
            | "text"
            | "patch"
            | "surface"
            | "bar"
            | "colorbar"
            | "image"
            | "scatter"
            | "histogram"
            | "boxplot"
            | "tiledlayout"
            | "rectangle"
            | "annotation"
    ) {
        return false;
    }
    if let Some(id) = handle_id(v) {
        let st = state().lock().unwrap();
        if st.deleted_handles.iter().any(|(t, i)| t == &ty && *i == id) {
            return false;
        }
    }
    true
}

/// True when `v` is a numeric scalar id of an open figure (used by
/// `ishandle`/`isgraphics`).
pub fn is_figure_handle(v: &Value) -> bool {
    let Value::Double(a) = v else {
        return false;
    };
    if a.numel() != 1 {
        return false;
    }
    let id = a.data()[0];
    if id < 1.0 || id.fract() != 0.0 {
        return false;
    }
    let id = id as usize;
    let st = state().lock().unwrap();
    st.figures.iter().any(|(i, _)| *i == id)
}

/// True when `v` is a numeric figure handle returned by `figure`/`gcf`
/// (as opposed to a plain numeric literal equal to an open figure id).
fn is_class_figure_handle(v: &Value) -> bool {
    if !is_figure_handle(v) {
        return false;
    }
    let Value::Double(a) = v else {
        return false;
    };
    if a.numel() != 1 {
        return false;
    }
    let id = a.data()[0] as usize;
    state().lock().unwrap().class_figure_ids.contains(&id)
}

/// Centralized `class()` name for graphics handles, without changing the
/// underlying handle value (figure ids stay numeric, object handles stay
/// structs with their `Type`/`Id` fields).
///
/// The three MATLAB class names reported in R9 D04 use their fully-qualified
/// forms; the remaining short names are kept for compatibility with the R4–R8
/// corpus and regression assertions.
pub fn handle_class_name(v: &Value) -> Option<&'static str> {
    if is_class_figure_handle(v) {
        return Some("matlab.ui.Figure");
    }
    if !is_graphics_value(v) {
        return None;
    }
    let Value::Struct(st) = v else {
        return None;
    };
    let ty = st
        .slot_of("Type")
        .and_then(|i| st.data().get(i))
        .and_then(|v| match v {
            Value::Char(c) => Some(c.as_string()),
            _ => None,
        })?
        .to_ascii_lowercase();
    match ty.as_str() {
        "figure" => Some("matlab.ui.Figure"),
        "scatter" => Some("matlab.graphics.chart.primitive.Scatter"),
        "tiledlayout" => Some("matlab.graphics.layout.TiledChartLayout"),
        "line" => Some("Line"),
        "axes" => Some("Axes"),
        "text" => Some("Text"),
        "patch" => Some("Patch"),
        "surface" => Some("Surface"),
        "bar" => Some("Bar"),
        "colorbar" => Some("ColorBar"),
        "image" => Some("Image"),
        "legend" => Some("Legend"),
        "histogram" => Some("Histogram"),
        "boxplot" => Some("BoxPlot"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use adytum_core::Dims;
    use std::sync::Mutex as TestMutex;

    static TEST_LOCK: TestMutex<()> = TestMutex::new(());

    fn reset_state() {
        let mut st = state().lock().unwrap();
        st.figures.clear();
        st.current = 0;
    }

    fn c(s: &str) -> Value {
        Value::Char(adytum_core::CharArray::row(s))
    }

    fn sample_figure() -> Figure {
        let mut f = Figure::new();
        {
            let ax = f.cur_mut();
            ax.title = "Demo".into();
            ax.xlabel = "x".into();
            ax.ylabel = "y".into();
            ax.grid = true;
            ax.legend = vec!["line".into()];
            ax.lines
                .push(Line::new(vec![0.0, 1.0, 2.0], vec![0.0, 1.0, 0.0], 0));
        }
        f
    }

    fn ink(rgb: &[u8]) -> usize {
        rgb.chunks(3).filter(|p| *p != [255u8, 255, 255]).count()
    }

    #[test]
    fn png_text_title_and_sgtitle_ink() {
        let with_title = sample_figure();
        let mut without_title = sample_figure();
        without_title.cur_mut().title = String::new();
        let (w, h, a) = render_png_rgb(&with_title);
        let (_, _, b) = render_png_rgb(&without_title);
        assert_eq!((w, h), (WIDTH, HEIGHT));
        let diff = a.chunks(3).zip(b.chunks(3)).filter(|(x, y)| x != y).count();
        assert!(diff > 20, "title pixels diff = {diff}");
        // sgtitle draws ink near the top of the page
        let mut f = sample_figure();
        f.sgtitle = "Top".into();
        let (_, _, c) = render_png_rgb(&f);
        let top_rows = WIDTH * 24 * 3;
        assert!(ink(&c[..top_rows]) > 0, "sgtitle should draw at the top");
    }

    #[test]
    fn png_text_legend_and_ticks() {
        let one = sample_figure();
        let mut two = sample_figure();
        two.cur_mut().legend = vec!["line".into(), "second".into()];
        let (_, _, a) = render_png_rgb(&one);
        let (_, _, b) = render_png_rgb(&two);
        assert!(ink(&b) > ink(&a), "two legend items should add ink");
        // tick labels below the axes box are non-blank for non-empty data
        let box_px = axes_box(&one, 0);
        let y1 = box_px[3] as usize;
        let (_, _, c) = render_png_rgb(&one);
        let mut tick_ink = 0usize;
        for y in (y1 + 6)..(y1 + 16).min(HEIGHT) {
            for x in 0..WIDTH {
                let i = (y * WIDTH + x) * 3;
                if c[i] != 255 || c[i + 1] != 255 || c[i + 2] != 255 {
                    tick_ink += 1;
                }
            }
        }
        assert!(tick_ink > 0, "tick labels should draw pixels");
    }

    #[test]
    fn draw_text_records_layout_boxes_and_cjk_fallback() {
        let mut rgb = vec![255u8; WIDTH * HEIGHT * 3];
        let mut layout = TextLayout::default();
        draw_text(
            &mut rgb,
            &mut layout,
            10,
            10,
            "Hi\nThere",
            1,
            (0, 0, 0),
            TextAlign::Left,
        );
        assert_eq!(layout.boxes.len(), 2);
        assert!(ink(&rgb) > 0);
        // Non-ASCII lines go through the system CJK font renderer.
        let mut a = vec![255u8; WIDTH * HEIGHT * 3];
        let mut la = TextLayout::default();
        draw_text(
            &mut a,
            &mut la,
            10,
            10,
            "\u{6b63}\u{5f26}",
            2,
            (0, 0, 0),
            TextAlign::Left,
        );
        assert!(ink(&a) > 20, "CJK glyphs should draw ink");
        assert!(la.boxes[0][2] - la.boxes[0][0] > 16);
        // Unknown codepoints still draw a placeholder box without panicking.
        let mut b = vec![255u8; WIDTH * HEIGHT * 3];
        let mut lb = TextLayout::default();
        draw_text(
            &mut b,
            &mut lb,
            10,
            10,
            "\u{10ffff}",
            1,
            (0, 0, 0),
            TextAlign::Left,
        );
        assert!(ink(&b) > 0);
    }

    #[test]
    fn font8x8_glyphs_have_ink() {
        for (i, glyph) in FONT8X8.iter().enumerate() {
            let code = 0x20 + i;
            let ink: u32 = glyph.iter().map(|r| r.count_ones()).sum();
            if code == 0x20 {
                assert_eq!(ink, 0, "space should be empty");
            } else {
                assert!(
                    ink > 0,
                    "glyph {:?} has no pixels",
                    char::from_u32(code as u32)
                );
            }
        }
    }

    #[test]
    fn format_tick_compact_and_scientific() {
        assert_eq!(format_tick(0.0), "0");
        assert_eq!(format_tick(-0.0), "0");
        assert_eq!(format_tick(-0.00001), "-1.00e-5");
        assert_eq!(format_tick(1.5), "1.5");
        assert_eq!(format_tick(2.0), "2");
        assert_eq!(format_tick(0.12345), "0.1235");
        assert!(format_tick(123456.0).contains('e'));
        assert!(format_tick(1e-5).contains('e'));
    }

    #[test]
    fn svg_contains_title_and_polyline() {
        let svg = render_svg(&sample_figure());
        assert!(svg.contains("<svg"));
        assert!(svg.contains("Demo"));
        assert!(svg.contains("<polyline"));
        assert!(svg.contains("<text"));
        assert!(svg.contains("line"));
    }

    fn cjk_figure() -> Figure {
        let mut f = sample_figure();
        f.cur_mut().title = "正弦 Demo".into();
        f.cur_mut().xlabel = "横轴".into();
        f.cur_mut().legend = vec!["数据".into()];
        f
    }

    fn pix(rgb: &[u8], x: usize, y: usize) -> [u8; 3] {
        let i = (y * WIDTH + x) * 3;
        [rgb[i], rgb[i + 1], rgb[i + 2]]
    }

    fn magic_value(n: usize) -> Value {
        crate::extra::magic(&[Value::scalar(n as f64)]).unwrap()
    }

    fn row_vec(xs: &[f64]) -> Value {
        Value::Double(adytum_core::NumericArray::from_column_major(
            Dims::matrix(1, xs.len()),
            xs.to_vec(),
        ))
    }

    fn render_current_png() -> Vec<u8> {
        let st = state().lock().unwrap();
        render_png_rgb(&st.figures[0].1).2
    }

    fn render_current_svg() -> String {
        let st = state().lock().unwrap();
        render_svg(&st.figures[0].1)
    }

    #[test]
    fn fill_polygon_renders_face_and_svg_polygon() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        fill(&[row_vec(&[0.0, 2.0, 1.0]), row_vec(&[0.0, 0.0, 2.0]), c("r")]).unwrap();
        let (inside, outside) = {
            let st = state().lock().unwrap();
            let fig = &st.figures[0].1;
            assert_eq!(fig.axes[0].polygons.len(), 1);
            let data = bounds(&fig.axes[0]);
            let box_px = axes_box(fig, 0);
            (
                map_point(1.0, 0.5, &data, &box_px),
                map_point(1.9, 1.9, &data, &box_px),
            )
        };
        let rgb = render_current_png();
        assert_eq!(pix(&rgb, inside.0 as usize, inside.1 as usize), [255, 0, 0]);
        assert_ne!(
            pix(&rgb, outside.0 as usize, outside.1 as usize),
            [255, 0, 0]
        );
        let svg = render_current_svg();
        assert!(svg.contains("<polygon"), "SVG should contain a polygon");
        // patch() shares the same representation
        reset_state();
        let _ = figure(&[]);
        patch(&[row_vec(&[0.0, 1.0, 0.0]), row_vec(&[0.0, 0.0, 1.0]), c("b")]).unwrap();
        let st = state().lock().unwrap();
        assert_eq!(st.figures[0].1.axes[0].polygons.len(), 1);
        assert_eq!(st.figures[0].1.axes[0].polygons[0].face, Some([0, 0, 255]));
    }

    #[test]
    fn quiver3_peaks_sphere_cylinder_plotmatrix() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        quiver3(&[
            row_vec(&[0.0, 1.0]),
            row_vec(&[0.0, 0.0]),
            row_vec(&[0.0, 0.0]),
            row_vec(&[1.0, 0.0]),
            row_vec(&[0.0, 1.0]),
            row_vec(&[0.0, 0.0]),
        ])
        .unwrap();
        {
            let st = state().lock().unwrap();
            assert_eq!(st.figures[0].1.axes[0].lines3d.len(), 2);
        }
        // peaks: analytic 49x49, max and centre values from the formula
        match peaks(&[]).unwrap() {
            Value::Double(a) => {
                assert_eq!(a.data().len(), 49 * 49);
                let max = a.data().iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                assert!((max - 8.075_173_545_159_231).abs() < 1e-9, "max={max}");
                // MATLAB (25,25) 1-based -> (r=24, c=24) column-major index 24 + 24*49
                assert!((a.data()[24 + 24 * 49] - 0.981_011_843_123_846_3).abs() < 1e-12);
            }
            other => panic!("unexpected {other:?}"),
        }
        // sphere(8) -> 9x9 unit sphere grids
        let sv = sphere(&[Value::scalar(8.0)], 3).unwrap();
        assert_eq!(sv.len(), 3);
        let get = |v: &Value| match v {
            Value::Double(a) => a.data().to_vec(),
            _ => panic!(),
        };
        let (x, y, z) = (get(&sv[0]), get(&sv[1]), get(&sv[2]));
        assert_eq!((x.len(), y.len(), z.len()), (81, 81, 81));
        for i in 0..81 {
            let r = x[i] * x[i] + y[i] * y[i] + z[i] * z[i];
            assert!((r - 1.0).abs() < 1e-12);
        }
        // cylinder(1, 10) -> 2 x 11
        let cv = cylinder(&[Value::scalar(1.0), Value::scalar(10.0)], 3).unwrap();
        assert_eq!(cv.len(), 3);
        match &cv[0] {
            Value::Double(a) => assert_eq!((a.dims().rows(), a.dims().cols()), (2, 11)),
            _ => panic!(),
        }
        // plotmatrix(10x3) -> 3x3 axes
        reset_state();
        let _ = figure(&[]);
        let mut vals = vec![0.0; 30];
        for (i, v) in vals.iter_mut().enumerate() {
            *v = ((i * 7) % 11) as f64 / 10.0;
        }
        let m = Value::Double(adytum_core::NumericArray::from_column_major(
            Dims::matrix(10, 3),
            vals,
        ));
        plotmatrix(&[m]).unwrap();
        let st = state().lock().unwrap();
        let fig = &st.figures[0].1;
        assert_eq!(fig.axes.len(), 9, "plotmatrix(10x3) should create 9 axes");
        assert_eq!(fig.layout, Some((3, 3)));
        let _ = noop_3d(&[c("interp")]);
    }

    #[test]
    fn text_and_annotation_add_ink() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        plot(&[row_vec(&[0.0, 1.0]), row_vec(&[0.0, 1.0])]).unwrap();
        let base = ink(&render_current_png());
        text(&[
            Value::scalar(0.5),
            Value::scalar(0.5),
            c("hello"),
            c("FontSize"),
            Value::scalar(12.0),
            c("Color"),
            c("r"),
        ])
        .unwrap();
        let with_text = ink(&render_current_png());
        assert!(
            with_text > base,
            "text should add ink ({with_text} vs {base})"
        );
        annotation(&[
            c("textbox"),
            row_vec(&[0.1, 0.1, 0.3, 0.1]),
            c("String"),
            c("note"),
        ])
        .unwrap();
        let with_box = ink(&render_current_png());
        assert!(with_box > with_text);
        annotation(&[
            c("textarrow"),
            row_vec(&[0.7, 0.9]),
            row_vec(&[0.2, 0.8]),
            c("String"),
            c("arr"),
        ])
        .unwrap();
        assert!(ink(&render_current_png()) > with_box);
    }

    #[test]
    fn rectangle_face_and_curvature_pixels() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        rectangle(&[
            c("Position"),
            row_vec(&[0.2, 0.2, 0.4, 0.4]),
            c("FaceColor"),
            row_vec(&[1.0, 0.0, 0.0]),
            c("EdgeColor"),
            c("none"),
        ])
        .unwrap();
        let (cx, cy) = {
            let st = state().lock().unwrap();
            let fig = &st.figures[0].1;
            let data = bounds(&fig.axes[0]);
            let box_px = axes_box(fig, 0);
            map_point(0.4, 0.4, &data, &box_px)
        };
        let rgb = render_current_png();
        assert_eq!(
            pix(&rgb, cx as usize, cy as usize),
            [255, 0, 0],
            "rectangle interior should be FaceColor"
        );
        // curvature [0.5 0.5] draws an ellipse: centre coloured, corner white
        reset_state();
        let _ = figure(&[]);
        rectangle(&[
            c("Position"),
            row_vec(&[0.0, 0.0, 1.0, 1.0]),
            c("Curvature"),
            row_vec(&[0.5, 0.5]),
            c("FaceColor"),
            c("b"),
            c("EdgeColor"),
            c("none"),
        ])
        .unwrap();
        let (c0, c1, corner) = {
            let st = state().lock().unwrap();
            let fig = &st.figures[0].1;
            let data = bounds(&fig.axes[0]);
            let box_px = axes_box(fig, 0);
            (
                map_point(0.5, 0.5, &data, &box_px),
                map_point(0.05, 0.05, &data, &box_px),
                0,
            )
        };
        let _ = corner;
        let rgb = render_current_png();
        assert_eq!(pix(&rgb, c0.0 as usize, c0.1 as usize), [0, 0, 255]);
        assert_eq!(pix(&rgb, c1.0 as usize, c1.1 as usize), [255, 255, 255]);
    }

    #[test]
    fn line_appends_and_set_get_limits() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        line(&[row_vec(&[0.0, 1.0]), row_vec(&[0.0, 1.0])]).unwrap();
        line(&[row_vec(&[0.0, 1.0]), row_vec(&[1.0, 0.0]), c("r--")]).unwrap();
        {
            let st = state().lock().unwrap();
            assert_eq!(st.figures[0].1.axes[0].lines.len(), 2, "line() must append");
        }
        let obj = gca(&[]).unwrap();
        set_fn(&[obj.clone(), c("XLim"), row_vec(&[0.0, 10.0])]).unwrap();
        let xl = get_fn(&[obj.clone(), c("XLim")]).unwrap();
        assert_eq!(xl, row_vec(&[0.0, 10.0]));
        zlim(&[row_vec(&[1.0, 5.0])]).unwrap();
        assert_eq!(zlim(&[]).unwrap(), row_vec(&[1.0, 5.0]));
        let err = set_fn(&[obj.clone(), c("Bogus"), Value::scalar(1.0)]).unwrap_err();
        assert!(err.to_string().contains("Adytum:InvalidProperty"), "{err}");
        let err = get_fn(&[obj, c("Nope")]).unwrap_err();
        assert!(err.to_string().contains("Adytum:InvalidProperty"), "{err}");
        // figure properties through the numeric figure handle
        set_fn(&[Value::scalar(1.0), c("Name"), c("win1")]).unwrap();
        match get_fn(&[Value::scalar(1.0), c("Name")]).unwrap() {
            Value::Char(a) => assert_eq!(a.as_string(), "win1"),
            other => panic!("expected char, got {other:?}"),
        }
        assert!(gco(&[]).is_ok());
    }

    #[test]
    fn tiledlayout_nexttile_and_heatmap_cells() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        tiledlayout(&[Value::scalar(2.0), Value::scalar(2.0)]).unwrap();
        for _ in 0..4 {
            nexttile(&[]).unwrap();
        }
        {
            let st = state().lock().unwrap();
            let fig = &st.figures[0].1;
            assert_eq!(fig.axes.len(), 4, "2x2 tiledlayout should create 4 axes");
            assert_eq!(fig.current, 3);
            let boxes: Vec<[f64; 4]> = (0..4).map(|i| axes_box(fig, i)).collect();
            assert!(boxes[0] != boxes[1] && boxes[1] != boxes[2] && boxes[2] != boxes[3]);
        }
        reset_state();
        let _ = figure(&[]);
        heatmap(&[
            row_vec(&[1.0, 2.0, 3.0]),
            row_vec(&[1.0, 2.0]),
            magic_value(3),
        ])
        .unwrap();
        let cmap = Cmap::default();
        let (hm, box_px, rgb) = {
            let st = state().lock().unwrap();
            let fig = &st.figures[0].1;
            let hm = fig.axes[0].heatmap.clone().expect("heatmap set");
            let box_px = axes_box(fig, 0);
            let (_, _, rgb) = render_png_rgb(fig);
            (hm, box_px, rgb)
        };
        let cw = (box_px[1] - box_px[0]) / hm.cols as f64;
        let ch = (box_px[3] - box_px[2]) / hm.rows as f64;
        let idx = hm.color_index(hm.z[0], None).unwrap();
        let cx = (box_px[0] + 0.5 * cw) as usize;
        let cy = (box_px[2] + 0.5 * ch) as usize;
        assert_eq!(pix(&rgb, cx, cy), cmap.lut[idx]);
        assert_ne!(pix(&rgb, cx, cy), [255, 255, 255]);
    }

    #[test]
    fn line_style_dashes_and_color() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        let xs: Vec<f64> = (1..=20).map(|i| i as f64).collect();
        let ys = vec![5.0; 20];
        plot(&[row_vec(&xs), row_vec(&ys), c("r--")]).unwrap();
        let (row_y, x_start, x_end) = {
            let st = state().lock().unwrap();
            let fig = &st.figures[0].1;
            let data = bounds(&fig.axes[0]);
            let box_px = axes_box(fig, 0);
            let (sx0, sy) = map_point(1.0, 5.0, &data, &box_px);
            let (sx1, _) = map_point(20.0, 5.0, &data, &box_px);
            (sy as usize, sx0.min(sx1) as usize, sx0.max(sx1) as usize)
        };
        let rgb = render_current_png();
        assert_eq!(rgb.len(), WIDTH * HEIGHT * 3);
        let mut reds = 0usize;
        let mut gaps = 0usize;
        let mut white_run = 0usize;
        for x in x_start..=x_end {
            let p = pix(&rgb, x, row_y);
            let is_red = p[0] > 200 && p[1] < 80 && p[2] < 80;
            if is_red {
                if white_run >= 2 {
                    gaps += 1;
                }
                white_run = 0;
                reds += 1;
            } else if p == [255, 255, 255] {
                white_run += 1;
            }
        }
        assert!(reds > 50, "dashes should paint red pixels: {reds}");
        assert!(gaps >= 10, "dashed line should leave >=10 gaps, got {gaps}");
    }

    #[test]
    fn line_width_scales_ink() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        let xs: Vec<f64> = (1..=10).map(|i| i as f64).collect();
        let ys: Vec<f64> = (1..=10).map(|i| i as f64).collect();
        plot(&[
            row_vec(&xs),
            row_vec(&ys),
            c("b"),
            c("LineWidth"),
            Value::scalar(1.0),
        ])
        .unwrap();
        let ink1 = ink(&render_current_png());
        reset_state();
        let _ = figure(&[]);
        plot(&[
            row_vec(&xs),
            row_vec(&ys),
            c("b"),
            c("LineWidth"),
            Value::scalar(3.0),
        ])
        .unwrap();
        let ink3 = ink(&render_current_png());
        assert!(
            incl3_exceeds(ink3, ink1),
            "LineWidth=3 ink {ink3} should exceed 1.5x LineWidth=1 ink {ink1}"
        );
    }

    fn incl3_exceeds(ink3: usize, ink1: usize) -> bool {
        ink3 as f64 > 1.5 * ink1 as f64
    }

    #[test]
    fn markers_add_ink_and_svg_tags() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        let xs = vec![1.0, 2.0, 3.0];
        let ys = vec![2.0, 3.0, 1.0];
        plot(&[row_vec(&xs), row_vec(&ys)]).unwrap();
        let plain = ink(&render_current_png());
        reset_state();
        let _ = figure(&[]);
        plot(&[row_vec(&xs), row_vec(&ys), c("bo")]).unwrap();
        let with_marker = ink(&render_current_png());
        assert!(with_marker > plain, "circle markers should add ink");
        let svg = render_current_svg();
        assert!(svg.contains("<circle"), "circle marker in SVG");
        reset_state();
        let _ = figure(&[]);
        plot(&[row_vec(&xs), row_vec(&ys), c("rs")]).unwrap();
        let svg = render_current_svg();
        assert!(svg.matches("<rect ").count() >= 4, "square markers in SVG");
        reset_state();
        let _ = figure(&[]);
        plot(&[row_vec(&xs), row_vec(&ys), c("gd")]).unwrap();
        assert!(
            render_current_svg().contains("<polygon"),
            "diamond marker in SVG"
        );
        reset_state();
        let _ = figure(&[]);
        plot(&[row_vec(&xs), row_vec(&ys), c("k+")]).unwrap();
        assert!(
            render_current_svg().matches("<line ").count() >= 6,
            "plus marker in SVG"
        );
    }

    #[test]
    fn unknown_property_and_bad_values_error() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        let xs = vec![1.0, 2.0];
        let ys = vec![1.0, 2.0];
        let err = plot(&[row_vec(&xs), row_vec(&ys), c("Bogus")]).unwrap_err();
        assert!(
            err.to_string().contains("Adytum:InvalidProperty"),
            "unexpected error: {err}"
        );
        let err = plot(&[
            row_vec(&xs),
            row_vec(&ys),
            c("LineWidth"),
            Value::scalar(0.0),
        ])
        .unwrap_err();
        assert!(err.to_string().contains("InvalidArgument"), "{err}");
        let err = plot(&[row_vec(&xs), row_vec(&ys), c("LineStyle"), c("nope")]).unwrap_err();
        assert!(err.to_string().contains("InvalidArgument"), "{err}");
    }

    #[test]
    fn plot_style_orders_equivalent() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        let xs = vec![1.0, 2.0, 3.0];
        let ys = vec![3.0, 1.0, 2.0];
        plot(&[
            row_vec(&xs),
            row_vec(&ys),
            c("--"),
            c("LineWidth"),
            Value::scalar(3.0),
        ])
        .unwrap();
        let png_a = render_current_png();
        let svg_a = render_current_svg();
        reset_state();
        let _ = figure(&[]);
        plot(&[
            row_vec(&xs),
            row_vec(&ys),
            c("LineWidth"),
            Value::scalar(3.0),
            c("LineStyle"),
            c("--"),
        ])
        .unwrap();
        let png_b = render_current_png();
        let svg_b = render_current_svg();
        assert_eq!(png_a, png_b, "format vs property order must match");
        assert_eq!(svg_a, svg_b);
        assert!(svg_a.contains("stroke-dasharray=\"8,4\""));
        assert!(svg_a.contains("stroke-width=\"3.0\""));
    }

    #[test]
    fn plot_format_parser_variants() {
        assert_eq!(
            parse_plot_format("r--"),
            Some((Some([255, 0, 0]), Some(LineStyle::Dashed), None))
        );
        let (col, style, marker) = parse_plot_format("b-o").unwrap();
        assert_eq!(col, Some([0, 0, 255]));
        assert_eq!(style, Some(LineStyle::Solid));
        assert_eq!(marker, Some(Marker::Circle));
        let (col, style, marker) = parse_plot_format("#ff8800:").unwrap();
        assert_eq!(col, Some([0xff, 0x88, 0x00]));
        assert_eq!(style, Some(LineStyle::Dotted));
        assert_eq!(marker, None);
        assert!(parse_plot_format("Bogus").is_none());
        let (_, style, marker) = parse_plot_format("-.d").unwrap();
        assert_eq!(style, Some(LineStyle::DashDot));
        assert_eq!(marker, Some(Marker::Diamond));
    }

    #[test]
    fn imagesc_grid_pixels_and_row_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        let m = magic_value(8);
        imagesc(std::slice::from_ref(&m)).unwrap();
        let cmap = Cmap::default();
        let (hm, box_px, rgb) = {
            let st = state().lock().unwrap();
            let fig = &st.figures[0].1;
            assert!(
                fig.axes[0].lines.is_empty(),
                "imagesc must not create lines"
            );
            assert!(fig.axes[0].heatmap.is_some());
            let hm = fig.axes[0].heatmap.clone().unwrap();
            let box_px = axes_box(fig, 0);
            let (_, _, rgb) = render_png_rgb(fig);
            (hm, box_px, rgb)
        };
        assert_eq!((hm.rows, hm.cols), (8, 8));
        let cw = (box_px[1] - box_px[0]) / 8.0;
        let ch = (box_px[3] - box_px[2]) / 8.0;
        for r in 0..8 {
            for c in 0..8 {
                let v = hm.z[r * 8 + c];
                let idx = hm.color_index(v, None).unwrap();
                let cx = (box_px[0] + (c as f64 + 0.5) * cw) as usize;
                let cy = (box_px[2] + (r as f64 + 0.5) * ch) as usize;
                assert_eq!(pix(&rgb, cx, cy), cmap.lut[idx], "cell ({r},{c}) v={v}");
            }
        }
        // flipud(A): the original bottom row becomes the top row.
        let data = match &m {
            Value::Double(a) => a.data().to_vec(),
            _ => unreachable!(),
        };
        let mut fdata = vec![0.0; 64];
        for c in 0..8 {
            for r in 0..8 {
                fdata[c * 8 + r] = data[c * 8 + (7 - r)];
            }
        }
        let fm = Value::Double(adytum_core::NumericArray::from_column_major(
            Dims::matrix(8, 8),
            fdata,
        ));
        let _ = clf(&[]);
        imagesc(&[fm]).unwrap();
        let (hm2, rgb2) = {
            let st = state().lock().unwrap();
            let fig = &st.figures[0].1;
            let hm2 = fig.axes[0].heatmap.clone().unwrap();
            let (_, _, rgb2) = render_png_rgb(fig);
            (hm2, rgb2)
        };
        assert_eq!(
            hm2.z[0],
            hm.z[7 * 8],
            "top-left must equal original bottom-left"
        );
        let idx = hm2.color_index(hm2.z[0], None).unwrap();
        let cx = (box_px[0] + 0.5 * cw) as usize;
        let cy = (box_px[2] + 0.5 * ch) as usize;
        assert_eq!(pix(&rgb2, cx, cy), cmap.lut[idx]);
    }

    #[test]
    fn imagesc_clim_and_colormap() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        let m = magic_value(8);
        imagesc(&[m]).unwrap();
        let limits = Value::Double(adytum_core::NumericArray::from_column_major(
            Dims::matrix(1, 2),
            vec![0.0, 100.0],
        ));
        caxis(&[limits]).unwrap();
        let cmap = Cmap::default();
        let (hm, box_px, rgb) = {
            let st = state().lock().unwrap();
            let fig = &st.figures[0].1;
            let hm = fig.axes[0].heatmap.clone().unwrap();
            let box_px = axes_box(fig, 0);
            let (_, _, rgb) = render_png_rgb(fig);
            (hm, box_px, rgb)
        };
        let cw = (box_px[1] - box_px[0]) / 8.0;
        let ch = (box_px[3] - box_px[2]) / 8.0;
        let v = hm.z[0];
        let expected = hm.color_index(v, Some((0.0, 100.0))).unwrap();
        assert!(
            expected < hm.color_index(v, None).unwrap(),
            "clim should lower the index"
        );
        let cx = (box_px[0] + 0.5 * cw) as usize;
        let cy = (box_px[2] + 0.5 * ch) as usize;
        assert_eq!(pix(&rgb, cx, cy), cmap.lut[expected]);
        // colormap('gray') switches the LUT
        colormap(&[c("gray")]).unwrap();
        let gray = Cmap::by_name("gray").unwrap();
        let rgb2 = {
            let st = state().lock().unwrap();
            render_png_rgb(&st.figures[0].1).2
        };
        assert_eq!(pix(&rgb2, cx, cy), gray.lut[expected]);
        // invalid clim values are rejected
        let bad = Value::Double(adytum_core::NumericArray::from_column_major(
            Dims::matrix(1, 2),
            vec![5.0, 5.0],
        ));
        assert!(caxis(&[bad]).is_err());
        assert!(colormap(&[c("nope")]).is_err());
    }

    #[test]
    fn imagesc_colorbar_and_pcolor_outputs() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        let m = magic_value(8);
        pcolor(std::slice::from_ref(&m)).unwrap();
        let _ = colorbar(&[]);
        let (box_px, rgb) = {
            let st = state().lock().unwrap();
            let fig = &st.figures[0].1;
            assert!(fig.axes[0].lines.is_empty());
            let box_px = axes_box(fig, 0);
            let (_, _, rgb) = render_png_rgb(fig);
            (box_px, rgb)
        };
        let x1 = box_px[1] as usize;
        let mid_y = ((box_px[2] + box_px[3]) / 2.0) as usize;
        // colorbar strip (16px wide, starts 6px right of the box)
        let bar_px = pix(&rgb, x1 + 10, mid_y);
        assert_ne!(bar_px, [255, 255, 255], "colorbar strip should be coloured");
        // tick labels live to the right of the bar
        let mut tick_ink = 0usize;
        for y in (box_px[2] as usize)..(box_px[3] as usize) {
            for x in (x1 + 28)..WIDTH {
                let p = pix(&rgb, x, y);
                if p != [255, 255, 255] {
                    tick_ink += 1;
                }
            }
        }
        assert!(tick_ink > 0, "colorbar tick labels should draw ink");
        // SVG uses per-cell <rect fill="#rrggbb">
        let svg = {
            let st = state().lock().unwrap();
            render_svg(&st.figures[0].1)
        };
        assert!(svg.matches("<rect ").count() >= 64);
        assert!(svg.contains("fill=\"#"));
        let pdf = {
            let st = state().lock().unwrap();
            render_pdf(&st.figures[0].1)
        };
        let pdf_text = String::from_utf8_lossy(&pdf);
        assert!(pdf_text.matches(" re f").count() >= 64);
        assert!(pdf_text.contains(" rg"));
    }

    #[test]
    fn pdf_cjk_uses_outlines_not_question_marks() {
        let pdf = render_pdf(&cjk_figure());
        assert!(
            !pdf.windows(2).any(|w| w == b"??"),
            "PDF must not contain '??'"
        );
        let text = String::from_utf8_lossy(&pdf);
        // Chinese text is no longer present as text bytes in the PDF.
        assert!(!text.contains("正弦"));
        // Outlines emit cubic Bezier operators: count " c\n" lines > 10.
        let curves = text.matches(" c\n").count();
        assert!(
            curves > 10,
            "expected cubic outline operators, got {curves}"
        );
        // ASCII-only strings still use the font text operator.
        assert!(text.contains("BT /F1"));
        let eps = render_eps(&cjk_figure());
        let eps_text = String::from_utf8_lossy(&eps);
        assert!(
            eps_text.matches(" c\n").count() > 10,
            "EPS should contain outlines"
        );
    }

    #[test]
    fn pdf_missing_font_draws_placeholder_box() {
        let ops = crate::font::text_pdf_paths(None, "正弦", 16.0, 10.0, 20.0);
        assert!(
            ops.contains(" re\n"),
            "placeholder rectangle expected: {ops}"
        );
        assert!(ops.contains("S\n"));
        assert!(crate::font::cjk_warning_was_set());
    }

    #[test]
    fn svg_keeps_cjk_text_with_font_family() {
        let svg = render_svg(&cjk_figure());
        assert!(svg.contains("<text"));
        assert!(svg.contains("正弦"));
        assert!(
            svg.contains("font-family=\"Adytum Sans, PingFang SC, Noto Sans CJK SC, sans-serif\"")
        );
    }

    #[test]
    fn png_has_valid_signature_and_chunks() {
        let png = render_png(&sample_figure());
        assert_eq!(&png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        assert!(png.windows(4).any(|w| w == b"IHDR"));
        assert!(png.windows(4).any(|w| w == b"IDAT"));
        assert!(png.windows(4).any(|w| w == b"IEND"));
        assert!(png.len() > 100);
    }

    #[test]
    fn figure_plot_hold_and_saveas() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[]);
        assert_eq!(gcf(&[]).unwrap(), Value::scalar(1.0));
        assert!(plot(&[Value::scalar(1.0), Value::scalar(2.0)]).is_ok());
        assert!(plot(&[Value::scalar(3.0), Value::scalar(4.0)]).is_ok());
        let _ = hold(&[c("on")]);
        assert!(title(&[c("T")]).is_ok());
        let path = std::env::temp_dir().join("adytum_graphics_smoke.svg");
        assert!(saveas(&[c(&path.display().to_string())]).is_ok());
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("<polyline"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn scatter_bar_hist_and_subplot_render() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[Value::scalar(1.0)]);
        let _ = clf(&[]);
        assert!(
            scatter(
                &[Value::Double(adytum_core::NumericArray::from_column_major(
                    Dims::matrix(1, 3),
                    vec![1.0, 2.0, 3.0]
                ))]
            )
            .is_ok()
        );
        let svg = render_svg(&state().lock().unwrap().figures[0].1);
        assert!(svg.contains("<circle"));

        let _ = clf(&[]);
        assert!(
            bar(
                &[Value::Double(adytum_core::NumericArray::from_column_major(
                    Dims::matrix(1, 3),
                    vec![1.0, 3.0, 2.0]
                ))]
            )
            .is_ok()
        );
        let svg = render_svg(&state().lock().unwrap().figures[0].1);
        assert!(svg.contains("<rect"));
        assert!(svg.contains("#1f77b4"));

        let _ = clf(&[]);
        assert!(
            hist(&[
                Value::Double(adytum_core::NumericArray::from_column_major(
                    Dims::matrix(1, 6),
                    vec![1.0, 2.0, 2.0, 3.0, 3.0, 3.0]
                )),
                Value::scalar(3.0)
            ])
            .is_ok()
        );
        let svg = render_svg(&state().lock().unwrap().figures[0].1);
        assert!(svg.contains("<rect"));

        let _ = figure(&[Value::scalar(2.0)]);
        assert!(subplot(&[Value::scalar(1.0), Value::scalar(2.0), Value::scalar(2.0)]).is_ok());
        assert!(plot(&[Value::scalar(1.0), Value::scalar(2.0)]).is_ok());
        let fig = state().lock().unwrap().figures.last().unwrap().1.clone();
        assert_eq!(fig.axes.len(), 2);
        assert!(!fig.axes[1].lines.is_empty());
    }

    #[test]
    fn legend_and_axis_overrides() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_state();
        let _ = figure(&[Value::scalar(3.0)]);
        let _ = clf(&[]);
        let _ = title(&[c("T")]);
        let _ = legend(&[c("a"), c("b")]);
        let _ = axis(
            &[Value::Double(adytum_core::NumericArray::from_column_major(
                Dims::matrix(1, 4),
                vec![0.0, 10.0, 0.0, 5.0],
            ))],
        );
        let fig = state().lock().unwrap().figures.last().unwrap().1.clone();
        let ax = &fig.axes[fig.current];
        assert_eq!(ax.legend, vec!["a".to_string(), "b".to_string()]);
        assert_eq!(ax.xlim, Some((0.0, 10.0)));
        assert_eq!(ax.ylim, Some((0.0, 5.0)));
    }
}
