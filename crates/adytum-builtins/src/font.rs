//! Runtime CJK glyph support: a self-written TrueType (`glyf`) parser and
//! scanline rasterizer. No font files are bundled or distributed; the
//! renderer reads a user system font at runtime (see docs/provenance.md).

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use crate::graphics::TextAlign;

/// A parsed TrueType face (glyf outlines, horizontal metrics, cmap).
#[derive(Clone)]
pub struct Face {
    /// Design units per em (`head.unitsPerEm`).
    pub units_per_em: u16,
    /// Typographic ascender (`hhea.ascender`).
    pub ascender: i16,
    /// Typographic descender (`hhea.descender`, usually negative).
    pub descender: i16,
    /// Font bounding box `[xMin, yMin, xMax, yMax]`.
    pub bbox: [i16; 4],
    /// Number of glyphs in the face.
    pub num_glyphs: u16,
    /// Unicode code point to glyph id mapping (`cmap`).
    pub cmap: HashMap<u32, u16>,
    /// Glyph offsets into `glyf` (`loca`, byte offsets).
    pub loca: Vec<u32>,
    /// Raw `glyf` table bytes.
    pub glyf: Vec<u8>,
    /// Horizontal advances per glyph (`hmtx`).
    pub advances: Vec<u16>,
    /// Left side bearings per glyph (`hmtx`).
    pub lsb: Vec<i16>,
}

fn be_u16(d: &[u8], o: usize) -> Option<u16> {
    d.get(o..o + 2).map(|s| u16::from_be_bytes([s[0], s[1]]))
}
fn be_i16(d: &[u8], o: usize) -> Option<i16> {
    be_u16(d, o).map(|v| v as i16)
}
fn be_u32(d: &[u8], o: usize) -> Option<u32> {
    d.get(o..o + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// Loads a TrueType/TTC face from a file. Returns `None` for missing files or
/// malformed/truncated data (never panics).
pub fn load_font(path: &Path) -> Option<Face> {
    let data = std::fs::read(path).ok()?;
    parse_font(&data)
}

/// Parses a TrueType/TTC buffer. The first face of a TTC is used.
pub fn parse_font(data: &[u8]) -> Option<Face> {
    let mut base = 0usize;
    if data.get(0..4)? == b"ttcf" {
        let n = be_u32(data, 8)? as usize;
        if n == 0 {
            return None;
        }
        base = be_u32(data, 12)? as usize;
    }
    let num_tables = be_u16(data, base + 4)? as usize;
    if num_tables == 0 || num_tables > 512 {
        return None;
    }
    let mut tables: HashMap<[u8; 4], (usize, usize)> = HashMap::new();
    for i in 0..num_tables {
        let rec = base + 12 + i * 16;
        let tag = data.get(rec..rec + 4)?;
        let off = be_u32(data, rec + 8)? as usize;
        let len = be_u32(data, rec + 12)? as usize;
        if off.checked_add(len)? > data.len() {
            return None;
        }
        tables.insert([tag[0], tag[1], tag[2], tag[3]], (off, len));
    }
    let table = |tag: &[u8; 4]| tables.get(tag).copied();
    let (head, _) = table(b"head")?;
    let (hhea, _) = table(b"hhea")?;
    let (maxp, _) = table(b"maxp")?;
    let (hmtx, _) = table(b"hmtx")?;
    let (cmap_off, _) = table(b"cmap")?;
    let (loca_off, _) = table(b"loca")?;
    let (glyf_off, glyf_len) = table(b"glyf")?;
    let units_per_em = be_u16(data, head + 18)?;
    let bbox = [
        be_i16(data, head + 36)?,
        be_i16(data, head + 38)?,
        be_i16(data, head + 40)?,
        be_i16(data, head + 42)?,
    ];
    let index_to_loc = be_i16(data, head + 50)?;
    let ascender = be_i16(data, hhea + 4)?;
    let descender = be_i16(data, hhea + 6)?;
    let num_hmetrics = be_u16(data, hhea + 34)? as usize;
    let num_glyphs = be_u16(data, maxp + 4)?;
    if units_per_em == 0 || num_glyphs == 0 || num_hmetrics == 0 {
        return None;
    }
    let mut advances = vec![0u16; num_glyphs as usize];
    let mut lsb = vec![0i16; num_glyphs as usize];
    let mut last_adv = 0u16;
    for g in 0..num_glyphs as usize {
        if g < num_hmetrics {
            last_adv = be_u16(data, hmtx + g * 4)?;
            lsb[g] = be_i16(data, hmtx + g * 4 + 2)?;
        } else {
            lsb[g] = be_i16(data, hmtx + num_hmetrics * 4 + (g - num_hmetrics) * 2)?;
        }
        advances[g] = last_adv;
    }
    let mut loca = Vec::with_capacity(num_glyphs as usize + 1);
    for i in 0..=num_glyphs as usize {
        let v = if index_to_loc == 0 {
            be_u16(data, loca_off + i * 2)? as u32 * 2
        } else {
            be_u32(data, loca_off + i * 4)?
        };
        loca.push(v);
    }
    let glyf = data.get(glyf_off..glyf_off + glyf_len)?.to_vec();
    let cmap = parse_cmap(data, cmap_off)?;
    Some(Face {
        units_per_em,
        ascender,
        descender,
        bbox,
        num_glyphs,
        cmap,
        loca,
        glyf,
        advances,
        lsb,
    })
}

fn parse_cmap(data: &[u8], off: usize) -> Option<HashMap<u32, u16>> {
    let n = be_u16(data, off + 2)? as usize;
    let mut best12: Option<usize> = None;
    let mut best4: Option<usize> = None;
    for i in 0..n.min(64) {
        let rec = off + 4 + i * 8;
        let plat = be_u16(data, rec)?;
        let sub = off + be_u32(data, rec + 4)? as usize;
        let fmt = be_u16(data, sub)?;
        match fmt {
            12 if best12.is_none() || plat == 3 => best12 = Some(sub),
            4 if best4.is_none() || plat == 3 => best4 = Some(sub),
            _ => {}
        }
    }
    if let Some(sub) = best12 {
        return parse_cmap12(data, sub);
    }
    if let Some(sub) = best4 {
        return parse_cmap4(data, sub);
    }
    None
}

fn parse_cmap12(data: &[u8], sub: usize) -> Option<HashMap<u32, u16>> {
    let ngroups = be_u32(data, sub + 12)? as usize;
    // Hard caps keep malformed/truncated input from burning CPU or memory:
    // valid CJK faces have tens of thousands of small groups, the BMP-clamped
    // iteration budget bounds CPU and the map itself is bounded by 65k keys.
    if ngroups > 100_000 {
        return None;
    }
    let mut map = HashMap::new();
    let mut budget = 0usize;
    for i in 0..ngroups {
        let g = sub + 16 + i * 12;
        let start = be_u32(data, g)?;
        let end = be_u32(data, g + 4)?;
        let sgid = be_u32(data, g + 8)?;
        if end < start || start > 0xFFFF {
            continue;
        }
        let e = end.min(0xFFFF);
        for cp in start..=e {
            budget += 1;
            if budget > 2_000_000 {
                return None;
            }
            let gid = sgid.saturating_add(cp - start);
            if gid <= 0xFFFF && gid != 0 {
                map.insert(cp, gid as u16);
            }
        }
    }
    if map.is_empty() { None } else { Some(map) }
}

fn parse_cmap4(data: &[u8], sub: usize) -> Option<HashMap<u32, u16>> {
    let seg2 = be_u16(data, sub + 6)? as usize;
    let seg = (seg2 / 2).min(32_768);
    if seg == 0 {
        return None;
    }
    let end_off = sub + 14;
    let start_off = end_off + seg2 + 2;
    let delta_off = start_off + seg2;
    let range_off = delta_off + seg2;
    let mut map = HashMap::new();
    let mut budget = 0usize;
    for i in 0..seg {
        let end = be_u16(data, end_off + i * 2)? as u32;
        let start = be_u16(data, start_off + i * 2)? as u32;
        let delta = be_u16(data, delta_off + i * 2)?;
        let range = be_u16(data, range_off + i * 2)?;
        if start > end {
            continue;
        }
        for cp in start..=end.min(0xFFFE) {
            budget += 1;
            if budget > 2_000_000 {
                return None;
            }
            let gid = if range == 0 {
                ((cp + delta as u32) & 0xFFFF) as u16
            } else {
                let addr = range_off + i * 2 + range as usize + (cp as usize - start as usize) * 2;
                match be_u16(data, addr) {
                    Some(0) | None => 0,
                    Some(g) => (((g as u32) + delta as u32) & 0xFFFF) as u16,
                }
            };
            if gid != 0 {
                map.insert(cp, gid);
            }
        }
    }
    if map.is_empty() { None } else { Some(map) }
}

/// A decoded glyph point (font units unless scaled by the caller).
#[derive(Clone, Copy, Debug)]
pub struct Point {
    /// X coordinate (font units or scaled pixels).
    pub x: f64,
    /// Y coordinate (font units or scaled pixels).
    pub y: f64,
    /// True for on-curve points, false for Bézier control points.
    pub on: bool,
}

/// Decodes a glyph's contours (simple and composite glyphs).
pub fn glyph_contours(face: &Face, gid: u16) -> Vec<Vec<Point>> {
    let mut out = Vec::new();
    collect_contours(face, gid, 0, 0.0, 0.0, 1.0, &mut out);
    out
}

fn collect_contours(
    face: &Face,
    gid: u16,
    depth: usize,
    ox: f64,
    oy: f64,
    scale: f64,
    out: &mut Vec<Vec<Point>>,
) {
    if depth > 8 {
        return;
    }
    let Some(&start) = face.loca.get(gid as usize) else {
        return;
    };
    let Some(&end) = face.loca.get(gid as usize + 1) else {
        return;
    };
    if end <= start {
        return;
    }
    let base = start as usize;
    let limit = (end as usize).min(face.glyf.len());
    if base + 10 > limit {
        return;
    }
    // Restrict all reads to this glyph's byte range.
    let g = &face.glyf[..limit];
    let Some(ncont) = be_i16(g, base) else {
        return;
    };
    if ncont >= 0 {
        let n = ncont as usize;
        if n > 512 {
            return;
        }
        let mut p = base + 10;
        let mut ends = Vec::with_capacity(n);
        for _ in 0..n {
            if p + 2 > limit {
                return;
            }
            let Some(v) = be_u16(g, p) else { return };
            ends.push(v as usize);
            p += 2;
        }
        let Some(instr) = be_u16(g, p) else { return };
        p += 2 + instr as usize;
        let npts = ends.last().map(|e| e + 1).unwrap_or(0);
        if npts > 4096 {
            return;
        }
        let mut flags = Vec::with_capacity(npts);
        while flags.len() < npts {
            let Some(f) = g.get(p).copied() else { return };
            p += 1;
            flags.push(f);
            if f & 0x08 != 0 {
                let Some(rep) = g.get(p).copied() else { return };
                p += 1;
                for _ in 0..rep {
                    if flags.len() < npts {
                        flags.push(f);
                    }
                }
            }
        }
        let mut xs = Vec::with_capacity(npts);
        let mut x = 0i32;
        for f in &flags {
            let (dx, adv) = if f & 0x02 != 0 {
                let Some(v) = g.get(p).copied() else { return };
                (if f & 0x10 != 0 { v as i32 } else { -(v as i32) }, 1)
            } else if f & 0x10 != 0 {
                (0, 0)
            } else {
                let Some(v) = be_i16(g, p) else { return };
                (v as i32, 2)
            };
            p += adv;
            x += dx;
            xs.push(x as f64);
        }
        let mut ys = Vec::with_capacity(npts);
        let mut y = 0i32;
        for f in &flags {
            let (dy, adv) = if f & 0x04 != 0 {
                let Some(v) = g.get(p).copied() else { return };
                (if f & 0x20 != 0 { v as i32 } else { -(v as i32) }, 1)
            } else if f & 0x20 != 0 {
                (0, 0)
            } else {
                let Some(v) = be_i16(g, p) else { return };
                (v as i32, 2)
            };
            p += adv;
            y += dy;
            ys.push(y as f64);
        }
        let mut s0 = 0usize;
        for &e in &ends {
            if e < s0 || e >= npts {
                break;
            }
            let mut contour = Vec::with_capacity(e - s0 + 1);
            for i in s0..=e {
                contour.push(Point {
                    x: ox + xs[i] * scale,
                    y: oy + ys[i] * scale,
                    on: flags[i] & 1 != 0,
                });
            }
            out.push(contour);
            s0 = e + 1;
        }
    } else {
        // Composite glyph: append transformed components.
        let mut p = base + 10;
        let mut comps = 0usize;
        loop {
            comps += 1;
            if comps > 64 {
                return;
            }
            let Some(flags) = be_u16(g, p) else { return };
            let Some(sub_gid) = be_u16(g, p + 2) else {
                return;
            };
            p += 4;
            let words = flags & 0x0001 != 0;
            let xy_values = flags & 0x0002 != 0;
            let mut dx = 0.0f64;
            let mut dy = 0.0f64;
            if words {
                if xy_values {
                    let Some(a) = be_i16(g, p) else { return };
                    let Some(b) = be_i16(g, p + 2) else { return };
                    dx = a as f64;
                    dy = b as f64;
                }
                p += 4;
            } else {
                if xy_values {
                    let Some(a) = g.get(p).copied() else { return };
                    let Some(b) = g.get(p + 1).copied() else {
                        return;
                    };
                    dx = a as i8 as f64;
                    dy = b as i8 as f64;
                }
                p += 2;
            }
            let mut sc = 1.0f64;
            if flags & 0x0008 != 0 {
                let Some(v) = be_i16(g, p) else { return };
                sc = v as f64 / 16384.0;
                p += 2;
            } else if flags & 0x0040 != 0 {
                let Some(v) = be_i16(g, p) else { return };
                sc = v as f64 / 16384.0;
                p += 4;
            } else if flags & 0x0080 != 0 {
                p += 8;
            }
            collect_contours(
                face,
                sub_gid,
                depth + 1,
                ox + dx * scale,
                oy + dy * scale,
                scale * sc,
                out,
            );
            if flags & 0x0020 == 0 {
                break;
            }
        }
    }
}

/// A rasterized glyph bitmap (top-down rows) plus its offset from the pen
/// origin: bitmap pixel (0,0) sits at `(pen_x + left, baseline - top)`.
pub struct GlyphBitmap {
    /// Bitmap width in pixels.
    pub w: u16,
    /// Bitmap height in pixels.
    pub h: u16,
    /// Row-major coverage values (0..=255).
    pub alpha: Vec<u8>,
    /// Horizontal offset of the bitmap left edge from the pen origin.
    pub left: i32,
    /// Vertical distance from the baseline to the bitmap top (pixels).
    pub top: i32,
}

fn flatten_contour(pts: &[Point], s: f64) -> Vec<(f64, f64)> {
    let n = pts.len();
    if n == 0 {
        return Vec::new();
    }
    let mut poly: Vec<(f64, f64)> = Vec::new();
    let (start, first_idx) = if pts[0].on {
        ((pts[0].x * s, pts[0].y * s), 1usize)
    } else if pts[n - 1].on {
        ((pts[n - 1].x * s, pts[n - 1].y * s), 0usize)
    } else {
        (
            (
                (pts[0].x + pts[n - 1].x) / 2.0 * s,
                (pts[0].y + pts[n - 1].y) / 2.0 * s,
            ),
            0usize,
        )
    };
    poly.push(start);
    let mut cur = start;
    let mut count = 0usize;
    while count < n {
        let idx = (first_idx + count) % n;
        let p = pts[idx];
        if p.on {
            let q = (p.x * s, p.y * s);
            if q != cur {
                poly.push(q);
                cur = q;
            }
            count += 1;
        } else {
            let px = p.x * s;
            let py = p.y * s;
            let next = pts[(idx + 1) % n];
            // Consecutive off-curve points imply an on-curve midpoint. In
            // either case the current off-curve point is consumed, so `count`
            // always advances (an `adv` of 0 would loop forever and grow
            // `poly` without bound).
            let (ex, ey) = if next.on {
                (next.x * s, next.y * s)
            } else {
                ((p.x + next.x) / 2.0 * s, (p.y + next.y) / 2.0 * s)
            };
            let chord = ((ex - cur.0).powi(2) + (ey - cur.1).powi(2)).sqrt();
            let steps = ((chord / 2.0).ceil() as usize).clamp(4, 12);
            for k in 1..=steps {
                let t = k as f64 / steps as f64;
                let mt = 1.0 - t;
                poly.push((
                    mt * mt * cur.0 + 2.0 * mt * t * px + t * t * ex,
                    mt * mt * cur.1 + 2.0 * mt * t * py + t * t * ey,
                ));
            }
            cur = (ex, ey);
            count += 1;
        }
    }
    poly
}

fn point_in_polys(polys: &[Vec<(f64, f64)>], x: f64, y: f64) -> bool {
    let mut winding = 0i32;
    for poly in polys {
        let n = poly.len();
        for i in 0..n {
            let (x1, y1) = poly[i];
            let (x2, y2) = poly[(i + 1) % n];
            let cross = (x2 - x1) * (y - y1) - (x - x1) * (y2 - y1);
            if y1 <= y {
                if y2 > y && cross > 0.0 {
                    winding += 1;
                }
            } else if y2 <= y && cross < 0.0 {
                winding -= 1;
            }
        }
    }
    winding != 0
}

/// Rasterizes a glyph at `px` pixels per em with 4x4 supersampling.
pub fn rasterize_glyph(face: &Face, gid: u16, px: u16) -> GlyphBitmap {
    let upem = face.units_per_em.max(1) as f64;
    let s = px as f64 / upem;
    let contours = glyph_contours(face, gid);
    let polys: Vec<Vec<(f64, f64)>> = contours
        .iter()
        .map(|c| flatten_contour(c, s))
        .filter(|p| p.len() >= 3)
        .collect();
    if polys.is_empty() {
        return GlyphBitmap {
            w: 0,
            h: 0,
            alpha: Vec::new(),
            left: 0,
            top: 0,
        };
    }
    let (mut minx, mut miny, mut maxx, mut maxy) = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for poly in &polys {
        for &(x, y) in poly {
            minx = minx.min(x);
            miny = miny.min(y);
            maxx = maxx.max(x);
            maxy = maxy.max(y);
        }
    }
    if !minx.is_finite() || !miny.is_finite() || !maxx.is_finite() || !maxy.is_finite() {
        return GlyphBitmap {
            w: 0,
            h: 0,
            alpha: Vec::new(),
            left: 0,
            top: 0,
        };
    }
    let left64 = minx.floor() as i64 - 1;
    let right64 = maxx.ceil() as i64 + 1;
    let top64 = maxy.ceil() as i64 + 1;
    let bottom64 = miny.floor() as i64 - 1;
    let w64 = right64 - left64;
    let h64 = top64 - bottom64;
    // Reject absurd bounding boxes (malformed glyph data) instead of trying
    // to allocate them.
    if w64 <= 0 || h64 <= 0 || w64 > 2048 || h64 > 2048 || w64 * h64 > 4_000_000 {
        return GlyphBitmap {
            w: 0,
            h: 0,
            alpha: Vec::new(),
            left: 0,
            top: 0,
        };
    }
    let (left, top) = (left64 as i32, top64 as i32);
    let w = w64 as u16;
    let h = h64 as u16;
    let mut alpha = vec![0u8; w as usize * h as usize];
    const SS: usize = 4;
    for py in 0..h as i32 {
        for pxi in 0..w as i32 {
            let mut cover = 0usize;
            for sy in 0..SS {
                for sx in 0..SS {
                    let fx = left as f64 + pxi as f64 + (sx as f64 + 0.5) / SS as f64;
                    let fy = top as f64 - py as f64 - (sy as f64 + 0.5) / SS as f64;
                    if point_in_polys(&polys, fx, fy) {
                        cover += 1;
                    }
                }
            }
            if cover > 0 {
                alpha[py as usize * w as usize + pxi as usize] = ((cover * 255) / (SS * SS)) as u8;
            }
        }
    }
    GlyphBitmap {
        w,
        h,
        alpha,
        left,
        top,
    }
}

/// Warning flag set when a CJK glyph could not be drawn (warning printed once).
pub fn cjk_warning_flag() -> &'static AtomicBool {
    static FLAG: OnceLock<AtomicBool> = OnceLock::new();
    FLAG.get_or_init(|| AtomicBool::new(false))
}

/// True once a missing-font warning has been emitted.
pub fn cjk_warning_was_set() -> bool {
    cjk_warning_flag().load(Ordering::SeqCst)
}

fn warn_no_cjk_once() {
    let flag = cjk_warning_flag();
    if !flag.swap(true, Ordering::SeqCst) {
        eprintln!(
            "warning: Adytum:NoCJKFont: no CJK system font (or missing glyph); drawing placeholder boxes"
        );
    }
}

fn find_font_path_with(override_path: Option<&str>) -> Option<String> {
    if let Some(p) = override_path {
        return if Path::new(p).is_file() {
            Some(p.to_string())
        } else {
            None
        };
    }
    const CANDIDATES: &[&str] = &[
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/STHeiti Medium.ttc",
        "/System/Library/Fonts/Supplemental/Songti.ttc",
        "/Library/Fonts/Arial Unicode.ttf",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
    ];
    CANDIDATES
        .iter()
        .find(|c| Path::new(c).is_file())
        .map(|c| c.to_string())
}

/// Finds a system CJK font path. `ADYTUM_FONT_PATH` (if set) is honoured
/// exclusively (no fallback) for testing the missing-font path.
pub fn find_font_path() -> Option<String> {
    let env = std::env::var("ADYTUM_FONT_PATH").ok();
    find_font_path_with(env.as_deref())
}

/// Loads a system CJK font (cached for the default search).
pub fn load_system_cjk() -> Option<(String, Face)> {
    static CACHE: OnceLock<Option<(String, Face)>> = OnceLock::new();
    if std::env::var("ADYTUM_FONT_PATH").is_ok() {
        let path = find_font_path()?;
        let face = load_font(Path::new(&path))?;
        return Some((path, face));
    }
    CACHE
        .get_or_init(|| {
            let path = find_font_path()?;
            let face = load_font(Path::new(&path))?;
            Some((path, face))
        })
        .clone()
}

/// Shared cached system face for the renderer.
pub(crate) fn system_face() -> Option<Arc<Face>> {
    static CACHE: OnceLock<Option<Arc<Face>>> = OnceLock::new();
    if std::env::var("ADYTUM_FONT_PATH").is_ok() {
        let path = find_font_path()?;
        return load_font(Path::new(&path)).map(Arc::new);
    }
    CACHE
        .get_or_init(|| {
            find_font_path()
                .and_then(|p| load_font(Path::new(&p)))
                .map(Arc::new)
        })
        .clone()
}

type GlyphCache = Mutex<HashMap<(char, u16), Arc<GlyphBitmap>>>;

fn glyph_cache() -> &'static GlyphCache {
    static CACHE: OnceLock<GlyphCache> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn cached_glyph(face: &Face, ch: char, px: u16) -> Option<Arc<GlyphBitmap>> {
    let gid = *face.cmap.get(&(ch as u32))?;
    let mut cache = glyph_cache().lock().unwrap();
    if let Some(g) = cache.get(&(ch, px)) {
        return Some(g.clone());
    }
    let g = Arc::new(rasterize_glyph(face, gid, px));
    cache.insert((ch, px), g.clone());
    Some(g)
}

fn char_advance(font: Option<&Face>, ch: char, px: u16) -> i32 {
    if ch.is_ascii() {
        let scale = (px as i32 / 8).max(1);
        return 6 * scale;
    }
    match font.and_then(|f| f.cmap.get(&(ch as u32)).map(|g| (f, *g))) {
        Some((f, gid)) => {
            let adv = f.advances.get(gid as usize).copied().unwrap_or(0) as f64;
            ((adv * px as f64 / f.units_per_em.max(1) as f64).round() as i32).max(1)
        }
        None => px as i32,
    }
}

fn blend_pixel(rgb: &mut [u8], w: usize, h: usize, x: i32, y: i32, color: (u8, u8, u8), a: u8) {
    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
        return;
    }
    let i = (y as usize * w + x as usize) * 3;
    if i + 2 >= rgb.len() {
        return;
    }
    let aa = a as u32;
    let src = [color.0, color.1, color.2];
    for k in 0..3 {
        let dst = rgb[i + k] as u32;
        rgb[i + k] = ((src[k] as u32 * aa + dst * (255 - aa)) / 255) as u8;
    }
}

fn draw_placeholder(
    rgb: &mut [u8],
    w: usize,
    h: usize,
    x: i32,
    y: i32,
    px: u16,
    color: (u8, u8, u8),
) {
    let p = px as i32;
    for k in 0..p {
        blend_pixel(rgb, w, h, x + k, y + 1, color, 255);
        blend_pixel(rgb, w, h, x + k, y + p - 1, color, 255);
        blend_pixel(rgb, w, h, x, y + k, color, 255);
        blend_pixel(rgb, w, h, x + p - 1, y + k, color, 255);
    }
}

/// Draws `text` at `px` pixels per em with the CJK face (ASCII falls back to
/// the built-in 8x8 font). `y` is the top of the line; `align` anchors `x`.
/// Returns the advance width in pixels. Missing font/glyph draws a `□`
/// placeholder box and raises the one-shot `Adytum:NoCJKFont` warning.
#[allow(clippy::too_many_arguments)]
pub fn text_ink(
    font: Option<&Face>,
    text: &str,
    px: u16,
    rgb: &mut [u8],
    w: usize,
    h: usize,
    x: i32,
    y: i32,
    color: (u8, u8, u8),
    align: TextAlign,
) -> i32 {
    let px = px.max(1);
    let total: i32 = text.chars().map(|c| char_advance(font, c, px)).sum();
    let mut pen_x = match align {
        TextAlign::Left => x,
        TextAlign::Center => x - total / 2,
        TextAlign::Right => x - total,
    };
    let baseline = match font {
        Some(f) => {
            y + ((f.ascender as f64 * px as f64 / f.units_per_em.max(1) as f64).round() as i32)
        }
        None => y + px as i32,
    };
    for ch in text.chars() {
        if ch.is_ascii() && (0x20..=0x7E).contains(&(ch as u32)) {
            let scale = (px as i32 / 8).max(1);
            let glyph = crate::graphics::FONT8X8[(ch as u32 - 0x20) as usize];
            for (row_idx, row) in glyph.iter().enumerate() {
                for col in 0..5 {
                    if row & (0x80 >> col) != 0 {
                        for dy in 0..scale {
                            for dx in 0..scale {
                                blend_pixel(
                                    rgb,
                                    w,
                                    h,
                                    pen_x + col * scale + dx,
                                    y + row_idx as i32 * scale + dy,
                                    color,
                                    255,
                                );
                            }
                        }
                    }
                }
            }
            pen_x += 6 * scale;
            continue;
        }
        match font.and_then(|f| cached_glyph(f, ch, px)) {
            Some(g) => {
                for py in 0..g.h as i32 {
                    for pxi in 0..g.w as i32 {
                        let a = g.alpha[py as usize * g.w as usize + pxi as usize];
                        if a > 0 {
                            blend_pixel(
                                rgb,
                                w,
                                h,
                                pen_x + g.left + pxi,
                                baseline - g.top + py,
                                color,
                                a,
                            );
                        }
                    }
                }
            }
            None => {
                warn_no_cjk_once();
                draw_placeholder(rgb, w, h, pen_x, y, px, color);
            }
        }
        pen_x += char_advance(font, ch, px);
    }
    total
}

/// Emits PDF path operators for one contour: quadratic segments are converted
/// to cubic Beziers (C = P0 + 2/3(Q-P0), C2 = P2 + 2/3(Q-P2)).
fn emit_contour_pdf(contour: &[Point], s: f64, ox: f64, oy: f64, out: &mut String) {
    let n = contour.len();
    if n == 0 {
        return;
    }
    let (start, first_idx) = if contour[0].on {
        (contour[0], 1usize)
    } else if contour[n - 1].on {
        (contour[n - 1], 0usize)
    } else {
        (
            Point {
                x: (contour[0].x + contour[n - 1].x) / 2.0,
                y: (contour[0].y + contour[n - 1].y) / 2.0,
                on: true,
            },
            0usize,
        )
    };
    out.push_str(&format!(
        "{:.2} {:.2} m\n",
        ox + start.x * s,
        oy + start.y * s
    ));
    let mut cur = (start.x, start.y);
    let mut count = 0usize;
    while count < n {
        let idx = (first_idx + count) % n;
        let p = contour[idx];
        if p.on {
            if (p.x, p.y) != cur {
                out.push_str(&format!("{:.2} {:.2} l\n", ox + p.x * s, oy + p.y * s));
                cur = (p.x, p.y);
            }
            count += 1;
        } else {
            let next = contour[(idx + 1) % n];
            let (ex, ey) = if next.on {
                (next.x, next.y)
            } else {
                ((p.x + next.x) / 2.0, (p.y + next.y) / 2.0)
            };
            let c1 = (
                cur.0 + 2.0 / 3.0 * (p.x - cur.0),
                cur.1 + 2.0 / 3.0 * (p.y - cur.1),
            );
            let c2 = (ex + 2.0 / 3.0 * (p.x - ex), ey + 2.0 / 3.0 * (p.y - ey));
            out.push_str(&format!(
                "{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n",
                ox + c1.0 * s,
                oy + c1.1 * s,
                ox + c2.0 * s,
                oy + c2.1 * s,
                ox + ex * s,
                oy + ey * s
            ));
            cur = (ex, ey);
            count += 1;
        }
    }
    out.push_str("h\n");
}

/// Emits PDF vector path operators for `text`, used for strings containing
/// non-ASCII characters so CJK renders as outlines (never as '?'). The caller
/// places the returned operators in a PDF content stream at baseline (x, y).
/// A missing font or glyph draws a placeholder box outline and raises the
/// one-shot `Adytum:NoCJKFont` warning.
pub fn text_pdf_paths(
    face: Option<&Face>,
    text: &str,
    size: f64,
    x: f64,
    baseline_y: f64,
) -> String {
    let mut out = String::new();
    let mut pen = x;
    let upem = face.map(|f| f.units_per_em.max(1) as f64).unwrap_or(1000.0);
    let s = size / upem;
    out.push_str("0.11 0.11 0.11 rg\n");
    out.push_str("0.11 0.11 0.11 RG\n");
    for ch in text.chars() {
        let gid = face.and_then(|f| f.cmap.get(&(ch as u32)).copied());
        match (face, gid) {
            (Some(f), Some(g)) => {
                let contours = glyph_contours(f, g);
                for c in &contours {
                    emit_contour_pdf(c, s, pen, baseline_y, &mut out);
                }
                if !contours.is_empty() {
                    out.push_str("f\n");
                }
                let adv = f.advances.get(g as usize).copied().unwrap_or(0) as f64;
                pen += adv * s;
            }
            _ => {
                warn_no_cjk_once();
                let w = (size * 0.8).max(2.0);
                let hh = (size * 0.8).max(2.0);
                let bx = pen + 1.0;
                let by = baseline_y - 0.2 * size + 1.0;
                out.push_str(&format!("1 w\n{bx:.2} {by:.2} {w:.2} {hh:.2} re\nS\n"));
                pen += size.max(1.0);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn current_rss_kb() -> u64 {
        if let Ok(s) = std::fs::read_to_string("/proc/self/statm") {
            if let Some(pages) = s
                .split_whitespace()
                .nth(1)
                .and_then(|v| v.parse::<u64>().ok())
            {
                return pages * 4;
            }
        }
        let pid = std::process::id().to_string();
        if let Ok(out) = std::process::Command::new("ps")
            .args(["-o", "rss=", "-p", &pid])
            .output()
        {
            return String::from_utf8_lossy(&out.stdout)
                .trim()
                .parse()
                .unwrap_or(0);
        }
        0
    }

    /// Second line of defence: a watchdog thread aborts this process when its
    /// RSS exceeds 400 MB, so a runaway allocation can never exhaust memory.
    fn guard_memory() {
        static STARTED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
        STARTED.get_or_init(|| {
            std::thread::spawn(|| {
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    let kb = current_rss_kb();
                    if kb > 400 * 1024 {
                        eprintln!(
                            "memory guard: RSS {} MB exceeded 400 MB — aborting",
                            kb / 1024
                        );
                        std::process::exit(3);
                    }
                }
            });
        });
    }

    #[test]
    fn system_cjk_font_loads() {
        guard_memory();
        let (path, face) = load_system_cjk().expect("a system CJK font should be found");
        assert!(!path.is_empty());
        assert!(face.units_per_em > 0);
        assert!(face.num_glyphs > 0);
        assert!(face.cmap.contains_key(&('正' as u32)));
        assert!(face.cmap.contains_key(&('弦' as u32)));
    }

    #[test]
    fn cjk_bitmaps_have_ink_and_scale() {
        guard_memory();
        let face = system_face().expect("font");
        for ch in ['正', '弦'] {
            let gid = *face.cmap.get(&(ch as u32)).expect("glyph");
            let b12 = rasterize_glyph(&face, gid, 12);
            let b24 = rasterize_glyph(&face, gid, 24);
            let ink12: u32 = b12.alpha.iter().map(|&a| a as u32).sum();
            let ink24: u32 = b24.alpha.iter().map(|&a| a as u32).sum();
            assert!(ink12 > 0, "{ch} px12 should have ink");
            assert!(
                ink24 > ink12,
                "{ch} px24 ink {ink24} should exceed px12 {ink12}"
            );
            assert!(b24.w > b12.w && b24.h > b12.h);
        }
        let contours = glyph_contours(&face, *face.cmap.get(&('正' as u32)).unwrap());
        assert!(!contours.is_empty());
    }

    #[test]
    fn missing_font_placeholder_and_warning_once() {
        guard_memory();
        let mut rgb = vec![255u8; 64 * 64 * 3];
        let before = cjk_warning_was_set();
        let adv = text_ink(
            None,
            "正",
            16,
            &mut rgb,
            64,
            64,
            4,
            4,
            (0, 0, 0),
            TextAlign::Left,
        );
        assert!(adv > 0);
        assert!(rgb.iter().any(|&b| b != 255), "placeholder box should draw");
        assert!(cjk_warning_was_set(), "warning flag should be set");
        let _ = before;
        // second call does not panic and keeps the flag set
        let _ = text_ink(
            None,
            "弦",
            16,
            &mut rgb,
            64,
            64,
            4,
            4,
            (0, 0, 0),
            TextAlign::Left,
        );
        assert!(cjk_warning_was_set());
        // explicit override path (as with ADYTUM_FONT_PATH=/nonexistent)
        assert!(find_font_path_with(Some("/nonexistent/font.ttf")).is_none());
        assert!(find_font_path_with(None).is_some());
    }

    #[test]
    fn truncated_font_input_does_not_panic() {
        guard_memory();
        let path = find_font_path().expect("system font path");
        let data = std::fs::read(&path).expect("read font");
        for len in [0usize, 4, 12, 64, 256, 1024, 4096, 65536] {
            let prefix = &data[..len.min(data.len())];
            let _ = parse_font(prefix);
        }
        assert!(parse_font(&data[..data.len().min(64)]).is_none());
        assert!(load_font(Path::new("/nonexistent/font.ttf")).is_none());
    }

    #[test]
    fn text_ink_draws_cjk_glyphs() {
        guard_memory();
        let face = system_face().expect("font");
        let mut rgb = vec![255u8; 128 * 64 * 3];
        let adv = text_ink(
            Some(&face),
            "正弦",
            24,
            &mut rgb,
            128,
            64,
            4,
            8,
            (0, 0, 0),
            TextAlign::Left,
        );
        assert!(adv > 24);
        let ink = rgb.chunks(3).filter(|p| *p != [255, 255, 255]).count();
        assert!(ink > 50, "CJK glyphs should draw ink, got {ink}");
        // ASCII mixed in still draws
        let mut rgb2 = vec![255u8; 128 * 64 * 3];
        let adv2 = text_ink(
            Some(&face),
            "A正",
            16,
            &mut rgb2,
            128,
            64,
            4,
            8,
            (0, 0, 0),
            TextAlign::Left,
        );
        assert!(adv2 > 0);
        assert!(rgb2.iter().any(|&b| b != 255));
    }
}
