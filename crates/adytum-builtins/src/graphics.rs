//! Minimal self-authored plotting stack (A-61): figure/axes state and
//! self-contained SVG/PNG rendering with no third-party graphics crate.
//!
//! Supported builtins: `figure`, `gcf`, `clf`, `plot`, `hold`, `grid`,
//! `title`, `xlabel`, `ylabel`, `saveas`, `print`.

use std::io::Write;
use std::sync::{Mutex, OnceLock};

use adytum_core::{AdytumError, Value, rt_error};

type R = Result<Value, AdytumError>;

const PALETTE: &[&str] = &[
    "#1f77b4", "#d62728", "#2ca02c", "#ff7f0e", "#9467bd", "#8c564b",
];
const WIDTH: usize = 640;
const HEIGHT: usize = 480;

#[derive(Clone)]
struct Line {
    xs: Vec<f64>,
    ys: Vec<f64>,
    color: usize,
}

#[derive(Clone)]
struct Figure {
    lines: Vec<Line>,
    title: String,
    xlabel: String,
    ylabel: String,
    grid: bool,
    hold: bool,
}

impl Figure {
    fn new() -> Self {
        Self {
            lines: Vec::new(),
            title: String::new(),
            xlabel: String::new(),
            ylabel: String::new(),
            grid: false,
            hold: false,
        }
    }
}

#[derive(Default)]
struct State {
    figures: Vec<(usize, Figure)>,
    current: usize,
}

fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(State::default()))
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

// Display formatting lives in `display`; call through the crate helper.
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

/// Builtin `figure` / `gcf`.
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
    Ok(Value::scalar(st.current as f64))
}

/// Builtin `gcf`: returns the id of the current figure.
pub fn gcf(_args: &[Value]) -> R {
    let st = state().lock().unwrap();
    let id = if st.figures.is_empty() {
        0.0
    } else {
        st.current as f64
    };
    Ok(Value::scalar(id))
}

/// Builtin `clf`: clears the current figure.
pub fn clf(_args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    if let Some(f) = current_figure_mut(&mut st) {
        *f = Figure::new();
    }
    Ok(Value::empty_double())
}

/// Builtin `plot` (first axes): plot(y) or plot(x, y).
/// Builtin `plot`: adds a line (or replaces lines when `hold` is off).
pub fn plot(args: &[Value]) -> R {
    let (xs, ys) = match args.len() {
        0 => {
            return Err(rt_error(
                "Adytum:InvalidCall",
                "plot: not enough input arguments",
            ));
        }
        1 => {
            let ys = real_vec(&args[0])?;
            let xs = (1..=ys.len()).map(|i| i as f64).collect();
            (xs, ys)
        }
        _ => {
            let xs = real_vec(&args[0])?;
            let ys = real_vec(&args[1])?;
            (xs, ys)
        }
    };
    if xs.len() != ys.len() {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "plot: x and y must have the same number of elements",
        ));
    }
    let mut st = state().lock().unwrap();
    if st.figures.is_empty() {
        st.figures.push((1, Figure::new()));
        st.current = 1;
    }
    if let Some(f) = current_figure_mut(&mut st) {
        if !f.hold {
            f.lines.clear();
        }
        let color = f.lines.len() % PALETTE.len();
        f.lines.push(Line { xs, ys, color });
    }
    Ok(Value::empty_double())
}

/// Builtin `hold`: toggles or sets line holding on the current figure.
pub fn hold(args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    if st.figures.is_empty() {
        st.figures.push((1, Figure::new()));
        st.current = 1;
    }
    let enable = match args.first().map(text_of).as_deref() {
        Some("on") => Some(true),
        Some("off") => Some(false),
        _ => None,
    };
    if let Some(f) = current_figure_mut(&mut st) {
        f.hold = enable.unwrap_or(!f.hold);
    }
    Ok(Value::empty_double())
}

/// Builtin `grid`: toggles or sets the grid on the current figure.
pub fn grid(args: &[Value]) -> R {
    let mut st = state().lock().unwrap();
    if st.figures.is_empty() {
        st.figures.push((1, Figure::new()));
        st.current = 1;
    }
    let enable = match args.first().map(text_of).as_deref() {
        Some("on") => Some(true),
        Some("off") => Some(false),
        _ => None,
    };
    if let Some(f) = current_figure_mut(&mut st) {
        f.grid = enable.unwrap_or(!f.grid);
    }
    Ok(Value::empty_double())
}

/// Builtin `title`: sets the axes title.
pub fn title(args: &[Value]) -> R {
    let text = first(args).map(text_of).unwrap_or_default();
    let mut st = state().lock().unwrap();
    if let Some(f) = current_figure_mut(&mut st) {
        f.title = text;
    }
    Ok(Value::empty_double())
}

/// Builtin `xlabel`: sets the x-axis label.
pub fn xlabel(args: &[Value]) -> R {
    let text = first(args).map(text_of).unwrap_or_default();
    let mut st = state().lock().unwrap();
    if let Some(f) = current_figure_mut(&mut st) {
        f.xlabel = text;
    }
    Ok(Value::empty_double())
}

/// Builtin `ylabel`: sets the y-axis label.
pub fn ylabel(args: &[Value]) -> R {
    let text = first(args).map(text_of).unwrap_or_default();
    let mut st = state().lock().unwrap();
    if let Some(f) = current_figure_mut(&mut st) {
        f.ylabel = text;
    }
    Ok(Value::empty_double())
}

/// Computes bounds and axis mapping for a figure.
fn bounds(fig: &Figure) -> ([f64; 4], [f64; 4]) {
    let mut xmin = f64::INFINITY;
    let mut xmax = f64::NEG_INFINITY;
    let mut ymin = f64::INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    for line in &fig.lines {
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
    let px = (xmax - xmin) * 0.05;
    let py = (ymax - ymin) * 0.05;
    let data = [xmin - px, xmax + px, ymin - py, ymax + py];
    let box_px = [70.0, (WIDTH - 30) as f64, 40.0, (HEIGHT - 50) as f64];
    (data, box_px)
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

/// Renders a figure as a standalone SVG document.
fn render_svg(fig: &Figure) -> String {
    let (data, box_px) = bounds(fig);
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"480\" viewBox=\"0 0 640 480\">\n",
    );
    out.push_str("<rect width=\"640\" height=\"480\" fill=\"#ffffff\"/>\n");
    let (x0, x1, y0, y1) = (box_px[0], box_px[1], box_px[2], box_px[3]);
    out.push_str(&format!(
        "<rect x=\"{x0}\" y=\"{y0}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#222222\"/>\n",
        x1 - x0,
        y1 - y0
    ));
    if fig.grid {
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
    for line in &fig.lines {
        let points: Vec<String> = line
            .xs
            .iter()
            .zip(line.ys.iter())
            .filter(|(x, y)| x.is_finite() && y.is_finite())
            .map(|(x, y)| {
                let (sx, sy) = map_point(*x, *y, &data, &box_px);
                format!("{sx},{sy}")
            })
            .collect();
        if points.is_empty() {
            continue;
        }
        out.push_str(&format!(
            "<polyline fill=\"none\" stroke=\"{}\" stroke-width=\"2\" points=\"{}\"/>\n",
            PALETTE[line.color % PALETTE.len()],
            points.join(" ")
        ));
    }
    out.push_str(&format!(
        "<text x=\"320\" y=\"24\" text-anchor=\"middle\" font-size=\"16\">{}</text>\n",
        escape_text(&fig.title)
    ));
    out.push_str(&format!(
        "<text x=\"320\" y=\"470\" text-anchor=\"middle\" font-size=\"14\">{}</text>\n",
        escape_text(&fig.xlabel)
    ));
    out.push_str(&format!(
        "<text x=\"18\" y=\"260\" text-anchor=\"middle\" font-size=\"14\" transform=\"rotate(-90 18 260)\">{}</text>\n",
        escape_text(&fig.ylabel)
    ));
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

/// Renders a figure as a pixel RGB PNG (axes, grid and data polylines).
/// Text labels are available in the SVG rendering.
fn render_png(fig: &Figure) -> Vec<u8> {
    let mut rgb = vec![255u8; WIDTH * HEIGHT * 3];
    let (data, box_px) = bounds(fig);
    let dark = (34, 34, 34);
    let light = (221, 221, 221);
    let (x0, x1, y0, y1) = (
        box_px[0] as i32,
        box_px[1] as i32,
        box_px[2] as i32,
        box_px[3] as i32,
    );
    if fig.grid {
        for k in 1..5 {
            let x = (box_px[0] + (box_px[1] - box_px[0]) * k as f64 / 5.0).round() as i32;
            let y = (box_px[2] + (box_px[3] - box_px[2]) * k as f64 / 5.0).round() as i32;
            draw_line(&mut rgb, x, y0, x, y1, light);
            draw_line(&mut rgb, x0, y, x1, y, light);
        }
    }
    draw_line(&mut rgb, x0, y0, x1, y0, dark);
    draw_line(&mut rgb, x0, y0, x0, y1, dark);
    draw_line(&mut rgb, x0, y1, x1, y1, dark);
    draw_line(&mut rgb, x1, y0, x1, y1, dark);
    for line in &fig.lines {
        let color = hex_color(PALETTE[line.color % PALETTE.len()]);
        let mut prev: Option<(i32, i32)> = None;
        for (&x, &y) in line.xs.iter().zip(line.ys.iter()) {
            if !x.is_finite() || !y.is_finite() {
                prev = None;
                continue;
            }
            let p = map_point(x, y, &data, &box_px);
            if let Some(q) = prev {
                draw_line(&mut rgb, q.0, q.1, p.0, p.1, color);
            }
            prev = Some(p);
        }
    }
    png_encode(WIDTH, HEIGHT, &rgb)
}

#[derive(Clone, Copy)]
enum Format {
    Png,
    Svg,
}

fn format_of(path: &str) -> Result<Format, AdytumError> {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".png") {
        Ok(Format::Png)
    } else if lower.ends_with(".svg") {
        Ok(Format::Svg)
    } else {
        Err(rt_error(
            "Adytum:Unsupported",
            "saveas: expected a .png or .svg filename",
        ))
    }
}

/// Builtin `saveas` / `print`: save the current figure to a `.png` or `.svg`.
/// Builtin `saveas` / `print`: saves the figure to `.svg` or `.png`.
pub fn saveas(args: &[Value]) -> R {
    let path_arg = args.iter().rev().find_map(|v| match v {
        Value::Char(a) => Some(a.as_string()),
        Value::String(a) => Some(a.data().first().cloned().unwrap_or_default()),
        _ => None,
    });
    let path = path_arg.ok_or_else(|| {
        rt_error(
            "Adytum:InvalidArgument",
            "saveas: expected a filename ending in .png or .svg",
        )
    })?;
    let fmt = format_of(&path)?;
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
    };
    std::fs::write(&path, &bytes).map_err(|e| {
        rt_error(
            "Adytum:FileWrite",
            format!("saveas: cannot write {path}: {e}"),
        )
    })?;
    Ok(Value::empty_double())
}

#[cfg(test)]
mod tests {
    use super::*;
    use adytum_core::CharArray;

    fn sample_figure() -> Figure {
        let mut f = Figure::new();
        f.title = "Demo".into();
        f.xlabel = "x".into();
        f.ylabel = "y".into();
        f.grid = true;
        f.lines.push(Line {
            xs: vec![0.0, 1.0, 2.0],
            ys: vec![0.0, 1.0, 0.0],
            color: 0,
        });
        f
    }

    #[test]
    fn svg_contains_title_and_polyline() {
        let svg = render_svg(&sample_figure());
        assert!(svg.contains("<svg"));
        assert!(svg.contains("Demo"));
        assert!(svg.contains("<polyline"));
        assert!(svg.contains("points="));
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
        let _ = figure(&[]);
        assert_eq!(gcf(&[]).unwrap(), Value::scalar(1.0));
        assert!(plot(&[Value::scalar(1.0), Value::scalar(2.0)]).is_ok());
        assert!(plot(&[Value::scalar(3.0), Value::scalar(4.0)]).is_ok());
        let _ = hold(&[Value::Char(CharArray::row("on"))]);
        assert!(title(&[Value::Char(CharArray::row("T"))]).is_ok());
        let path = std::env::temp_dir().join("adytum_graphics_smoke.svg");
        assert!(saveas(&[Value::Char(CharArray::row(&path.display().to_string()))]).is_ok());
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("<polyline"));
        let _ = std::fs::remove_file(&path);
    }
}
