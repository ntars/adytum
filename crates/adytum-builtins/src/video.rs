//! Bounded, pure-Rust video container reader for `VideoReader`.
//!
//! Supported containers:
//! - animated GIF (decoded through the permissively licensed `image` crate),
//! - uncompressed RGB24 AVI (RIFF parsing implemented here).
//!
//! All reads are bounded by file size, dimensions, frame count and total pixel
//! budget; unsupported containers produce `Adytum:InvalidFileId`.

use std::io::{Cursor, Read};

use adytum_core::{AdytumError, CharArray, Dims, IntArray, IntKind, StructArray, Value, rt_error};
use image::codecs::gif::GifDecoder;
use image::{AnimationDecoder, ImageDecoder};

const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;
const MAX_DIM: usize = 4096;
const MAX_FRAME_PIXELS: usize = 4 * 1024 * 1024;
const MAX_FRAMES: usize = 4096;
const MAX_TOTAL_PIXELS: u64 = 64 * 1024 * 1024;
const MAX_CHUNKS: usize = 65536;

fn vid_err(msg: impl Into<String>) -> AdytumError {
    rt_error("Adytum:InvalidFileId", msg)
}

/// Bounded metadata for a supported video file.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoInfo {
    /// Frame width in pixels.
    pub width: usize,
    /// Frame height in pixels.
    pub height: usize,
    /// Frames per second (average for GIF).
    pub frame_rate: f64,
    /// Number of decodable frames.
    pub num_frames: usize,
    /// Duration in seconds.
    pub duration: f64,
    /// File name/path as supplied by the caller.
    pub name: String,
    /// Detected container tag (`"gif"` or `"avi-rgb24"`).
    pub format: &'static str,
}

impl VideoInfo {
    /// Converts metadata to an Adytum scalar struct.
    pub fn to_value(&self) -> Value {
        Value::Struct(StructArray::from_column_major(
            Dims::scalar(),
            vec![
                "Width".to_string(),
                "Height".to_string(),
                "FrameRate".to_string(),
                "NumberOfFrames".to_string(),
                "Duration".to_string(),
                "Name".to_string(),
                "Format".to_string(),
            ],
            vec![
                Value::scalar(self.width as f64),
                Value::scalar(self.height as f64),
                Value::scalar(self.frame_rate),
                Value::scalar(self.num_frames as f64),
                Value::scalar(self.duration),
                Value::Char(CharArray::row(&self.name)),
                Value::Char(CharArray::row(self.format)),
            ],
        ))
    }
}

fn read_bounded_file(path: &str) -> Result<Vec<u8>, AdytumError> {
    let file = std::fs::File::open(path)
        .map_err(|e| vid_err(format!("cannot open video '{path}': {e}")))?;
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    if len > MAX_FILE_BYTES {
        return Err(vid_err("video file exceeds the 256 MiB bound"));
    }
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| vid_err(format!("cannot read video '{path}': {e}")))?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(vid_err("video file exceeds the 256 MiB bound"));
    }
    Ok(bytes)
}

fn check_geometry(width: usize, height: usize) -> Result<usize, AdytumError> {
    if width == 0
        || height == 0
        || width > MAX_DIM
        || height > MAX_DIM
        || width.saturating_mul(height) > MAX_FRAME_PIXELS
    {
        return Err(vid_err("video frame dimensions exceed supported bounds"));
    }
    Ok(width * height)
}

fn probe_gif(bytes: &[u8], path: &str) -> Result<VideoInfo, AdytumError> {
    let decoder = GifDecoder::new(Cursor::new(bytes))
        .map_err(|e| vid_err(format!("cannot decode GIF header: {e}")))?;
    let (w, h) = decoder.dimensions();
    let width = w as usize;
    let height = h as usize;
    let pixels = check_geometry(width, height)?;
    let mut count = 0usize;
    let mut delay_sum_ms = 0u64;
    let mut total_pixels = 0u64;
    for frame in decoder.into_frames() {
        if count >= MAX_FRAMES {
            return Err(vid_err("GIF exceeds the 4096 frame bound"));
        }
        let frame = frame.map_err(|e| vid_err(format!("cannot decode GIF frame: {e}")))?;
        let buf = frame.buffer();
        if buf.width() as usize != width || buf.height() as usize != height {
            return Err(vid_err("GIF sub-rectangle frames are not supported"));
        }
        total_pixels += pixels as u64;
        if total_pixels > MAX_TOTAL_PIXELS {
            return Err(vid_err("GIF total pixel budget exceeded"));
        }
        let (num, den) = frame.delay().numer_denom_ms();
        let ms = num.checked_div(den).unwrap_or(0);
        delay_sum_ms += ms as u64;
        count += 1;
    }
    if count == 0 {
        return Err(vid_err("GIF contains no frames"));
    }
    let avg_ms = if delay_sum_ms == 0 {
        100.0
    } else {
        delay_sum_ms as f64 / count as f64
    };
    let frame_rate = 1000.0 / avg_ms;
    Ok(VideoInfo {
        width,
        height,
        frame_rate,
        num_frames: count,
        duration: count as f64 * avg_ms / 1000.0,
        name: path.to_string(),
        format: "gif",
    })
}

fn u16le(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

fn u32le(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// Parses RIFF chunks in `[start, end)`, returning `(fourcc, payload_start, payload_end)`.
fn parse_chunks(
    data: &[u8],
    start: usize,
    end: usize,
) -> Result<Vec<([u8; 4], usize, usize)>, AdytumError> {
    let mut chunks = Vec::new();
    let mut pos = start;
    while pos + 8 <= end {
        if chunks.len() >= MAX_CHUNKS {
            return Err(vid_err("AVI contains too many RIFF chunks"));
        }
        let id = [data[pos], data[pos + 1], data[pos + 2], data[pos + 3]];
        let size = u32le(&data[pos + 4..pos + 8]) as usize;
        let payload = pos + 8;
        let payload_end = payload
            .checked_add(size)
            .ok_or_else(|| vid_err("RIFF chunk size overflow"))?;
        if payload_end > end {
            return Err(vid_err("truncated RIFF chunk"));
        }
        chunks.push((id, payload, payload_end));
        let next = payload_end + (size & 1);
        if next <= pos {
            break;
        }
        pos = next;
    }
    Ok(chunks)
}

fn find_movi(data: &[u8]) -> Result<(usize, usize, VideoInfo), AdytumError> {
    let top = parse_chunks(data, 12, data.len())?;
    let mut width = 0usize;
    let mut height = 0usize;
    let mut bitcount = 0u16;
    let mut compression = 1u32;
    let mut planes = 0u16;
    let mut frame_rate = 0.0f64;
    let mut movi = None;
    for (id, s, e) in top {
        if &id != b"LIST" || e - s < 4 {
            continue;
        }
        let kind = &data[s..s + 4];
        let sub = parse_chunks(data, s + 4, e)?;
        if kind == b"hdrl" {
            for (cid, cs, ce) in sub {
                if &cid == b"avih" {
                    if ce - cs < 56 {
                        return Err(vid_err("truncated AVI main header"));
                    }
                    let micros = u32le(&data[cs..cs + 4]) as f64;
                    if micros > 0.0 {
                        frame_rate = 1_000_000.0 / micros;
                    }
                } else if &cid == b"LIST" && ce - cs >= 4 && &data[cs..cs + 4] == b"strl" {
                    for (sid, ss, se) in parse_chunks(data, cs + 4, ce)? {
                        if &sid == b"strh" {
                            if se - ss < 56 {
                                return Err(vid_err("truncated AVI stream header"));
                            }
                            if &data[ss..ss + 4] == b"vids" {
                                let scale = u32le(&data[ss + 20..ss + 24]) as f64;
                                let rate = u32le(&data[ss + 24..ss + 28]) as f64;
                                if scale > 0.0 && rate > 0.0 {
                                    frame_rate = rate / scale;
                                }
                            }
                        } else if &sid == b"strf" {
                            if se - ss < 40 {
                                return Err(vid_err("truncated AVI bitmap info header"));
                            }
                            width = u32le(&data[ss + 4..ss + 8]) as usize;
                            let signed_height = u32le(&data[ss + 8..ss + 12]) as i32;
                            height = signed_height.unsigned_abs() as usize;
                            planes = u16le(&data[ss + 12..ss + 14]);
                            bitcount = u16le(&data[ss + 14..ss + 16]);
                            compression = u32le(&data[ss + 16..ss + 20]);
                        }
                    }
                }
            }
        } else if kind == b"movi" {
            movi = Some((s + 4, e));
        }
    }
    let pixel_count = check_geometry(width, height)?;
    if bitcount != 24 || compression != 0 || planes != 1 {
        return Err(vid_err(
            "only uncompressed RGB24 AVI (BI_RGB, 24 bpp) is supported",
        ));
    }
    if !frame_rate.is_finite() || frame_rate <= 0.0 || frame_rate > 100_000.0 {
        return Err(vid_err("AVI frame rate is invalid"));
    }
    let (ms, me) = movi.ok_or_else(|| vid_err("AVI has no movi list"))?;
    let stride = (width * 3).div_ceil(4) * 4;
    let expected = stride * height;
    let mut chunk_count = 0usize;
    for (fid, cs, ce) in parse_chunks(data, ms, me)? {
        if &fid == b"00db" || &fid == b"00dc" {
            if ce - cs != expected {
                return Err(vid_err("AVI frame chunk does not match RGB24 frame size"));
            }
            chunk_count += 1;
            if chunk_count > MAX_FRAMES {
                return Err(vid_err("AVI exceeds the 4096 frame bound"));
            }
        }
    }
    if chunk_count == 0 {
        return Err(vid_err("AVI contains no RGB24 frames"));
    }
    if chunk_count as u64 * pixel_count as u64 > MAX_TOTAL_PIXELS {
        return Err(vid_err("AVI total pixel budget exceeded"));
    }
    let num_frames = chunk_count;
    Ok((
        ms,
        me,
        VideoInfo {
            width,
            height,
            frame_rate,
            num_frames,
            duration: num_frames as f64 / frame_rate,
            name: String::new(),
            format: "avi-rgb24",
        },
    ))
}

fn probe_avi(bytes: &[u8], path: &str) -> Result<VideoInfo, AdytumError> {
    let (_, _, mut info) = find_movi(bytes)?;
    info.name = path.to_string();
    Ok(info)
}

fn avi_frame_bytes(bytes: &[u8], index: usize, info: &VideoInfo) -> Result<Vec<u8>, AdytumError> {
    let (ms, me, _) = find_movi(bytes)?;
    let width = info.width;
    let height = info.height;
    let stride = (width * 3).div_ceil(4) * 4;
    let mut found = 0usize;
    for (fid, cs, _ce) in parse_chunks(bytes, ms, me)? {
        if &fid == b"00db" || &fid == b"00dc" {
            if found == index {
                // RGB24 DIB rows are bottom-up and padded to 4-byte boundaries.
                let mut rgb = vec![0u8; width * height * 3];
                for y in 0..height {
                    let src = cs + (height - 1 - y) * stride;
                    let row = &bytes[src..src + width * 3];
                    let dst = y * width * 3;
                    rgb[dst..dst + width * 3].copy_from_slice(row);
                }
                return Ok(rgb);
            }
            found += 1;
        }
    }
    Err(vid_err("AVI frame index out of range"))
}

fn gif_frame_bytes(bytes: &[u8], index: usize, info: &VideoInfo) -> Result<Vec<u8>, AdytumError> {
    let decoder = GifDecoder::new(Cursor::new(bytes))
        .map_err(|e| vid_err(format!("cannot decode GIF header: {e}")))?;
    for (i, frame) in decoder.into_frames().enumerate() {
        if i >= info.num_frames {
            break;
        }
        let frame = frame.map_err(|e| vid_err(format!("cannot decode GIF frame: {e}")))?;
        if i == index {
            let buf = frame.buffer();
            if buf.width() as usize != info.width || buf.height() as usize != info.height {
                return Err(vid_err("GIF sub-rectangle frames are not supported"));
            }
            let mut rgb = Vec::with_capacity(info.width * info.height * 3);
            for p in buf.pixels() {
                rgb.push(p[0]);
                rgb.push(p[1]);
                rgb.push(p[2]);
            }
            return Ok(rgb);
        }
    }
    Err(vid_err("GIF frame index out of range"))
}

/// Probes a path and returns bounded video metadata.
pub fn probe(path: &str) -> Result<VideoInfo, AdytumError> {
    let bytes = read_bounded_file(path)?;
    probe_bytes(&bytes, path)
}

/// Probes an in-memory container (also used by unit tests).
pub fn probe_bytes(bytes: &[u8], path: &str) -> Result<VideoInfo, AdytumError> {
    if bytes.len() > MAX_FILE_BYTES as usize {
        return Err(vid_err("video file exceeds the 256 MiB bound"));
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        probe_gif(bytes, path)
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"AVI " {
        probe_avi(bytes, path)
    } else {
        Err(vid_err(
            "unsupported video container (expected animated GIF or uncompressed RGB24 AVI)",
        ))
    }
}

/// Decodes the 1-based `index`-th frame into row-major interleaved RGB bytes.
pub fn frame(path: &str, index: usize) -> Result<(Vec<u8>, usize, usize), AdytumError> {
    let bytes = read_bounded_file(path)?;
    let info = probe_bytes(&bytes, path)?;
    if index == 0 || index > info.num_frames {
        return Err(vid_err("frame index out of range"));
    }
    let rgb = if info.format == "gif" {
        gif_frame_bytes(&bytes, index - 1, &info)?
    } else {
        avi_frame_bytes(&bytes, index - 1, &info)?
    };
    Ok((rgb, info.width, info.height))
}

fn path_arg(args: &[Value]) -> Result<String, AdytumError> {
    match args.first() {
        Some(Value::Char(c)) => Ok(c.as_string()),
        Some(Value::String(s)) => Ok(s.data().first().cloned().unwrap_or_default()),
        _ => Err(rt_error("Adytum:InvalidArgument", "expected a file name")),
    }
}

fn rgb_to_value(rgb: &[u8], width: usize, height: usize) -> Value {
    let mut col = vec![0i64; rgb.len()];
    for y in 0..height {
        for x in 0..width {
            let p = y * width + x;
            col[x + y * height] = rgb[p * 3] as i64;
            col[x + y * height + height * width] = rgb[p * 3 + 1] as i64;
            col[x + y * height + 2 * height * width] = rgb[p * 3 + 2] as i64;
        }
    }
    Value::Int(IntArray::from_column_major_saturating(
        IntKind::U8,
        Dims::new(vec![height, width, 3]),
        col,
    ))
}

/// Builtin dispatch for the `VideoReader` backend.
pub fn dispatch(name: &str, args: &[Value]) -> Result<Value, AdytumError> {
    match name {
        "video_reader_probe" => Ok(probe(&path_arg(args)?)?.to_value()),
        "video_reader_frame" => {
            let path = path_arg(args)?;
            let idx = match args.get(1).and_then(|v| v.as_f64()) {
                Some(v) if v.fract() == 0.0 && v >= 1.0 => v as usize,
                _ => {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "frame index must be a positive integer",
                    ));
                }
            };
            let (rgb, w, h) = frame(&path, idx)?;
            Ok(rgb_to_value(&rgb, w, h))
        }
        _ => Err(vid_err("unknown video builtin")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal 2x2, 2-frame red/green animated GIF (100 ms per frame).
    const TWO_FRAME_GIF: &str = "47494638396102000200810000ff000000000000000000000021ff0b4e45545343415045322e30030100000021f904000a0000002c00000000020002000008060001080410100021f904010a0001002c00000000020002008100ff000000000000000000000806000108041010003b";

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    fn riff_chunk(id: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(id);
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(payload);
        if payload.len() % 2 == 1 {
            out.push(0);
        }
        out
    }

    /// Minimal 2x2 RGB24 uncompressed AVI with two distinct frames.
    fn two_frame_avi() -> Vec<u8> {
        let mut avih = vec![0u8; 56];
        avih[0..4].copy_from_slice(&50_000u32.to_le_bytes()); // 20 fps
        avih[16..20].copy_from_slice(&2u32.to_le_bytes());
        avih[24..28].copy_from_slice(&1u32.to_le_bytes());
        let mut strh = vec![0u8; 56];
        strh[0..4].copy_from_slice(b"vids");
        strh[20..24].copy_from_slice(&1u32.to_le_bytes()); // scale
        strh[24..28].copy_from_slice(&20u32.to_le_bytes()); // rate
        strh[32..36].copy_from_slice(&2u32.to_le_bytes());
        let mut strf = vec![0u8; 40];
        strf[0..4].copy_from_slice(&40u32.to_le_bytes());
        strf[4..8].copy_from_slice(&2u32.to_le_bytes()); // width
        strf[8..12].copy_from_slice(&2u32.to_le_bytes()); // height
        strf[12..14].copy_from_slice(&1u16.to_le_bytes()); // planes
        strf[14..16].copy_from_slice(&24u16.to_le_bytes()); // bpp
        strf[16..20].copy_from_slice(&0u32.to_le_bytes()); // BI_RGB
        let mut strl = Vec::new();
        strl.extend_from_slice(b"strl");
        strl.extend_from_slice(&riff_chunk(b"strh", &strh));
        strl.extend_from_slice(&riff_chunk(b"strf", &strf));
        let mut hdrl = Vec::new();
        hdrl.extend_from_slice(b"hdrl");
        hdrl.extend_from_slice(&riff_chunk(b"avih", &avih));
        hdrl.extend_from_slice(&riff_chunk(b"LIST", &strl));
        // 2x2 RGB24 rows padded to 4 bytes = 8 bytes/row, bottom-up.
        let red = [255u8, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0];
        let green = [0u8, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0];
        let mut movi = Vec::new();
        movi.extend_from_slice(b"movi");
        movi.extend_from_slice(&riff_chunk(b"00db", &red));
        movi.extend_from_slice(&riff_chunk(b"00db", &green));
        let mut body = Vec::new();
        body.extend_from_slice(b"AVI ");
        body.extend_from_slice(&riff_chunk(b"LIST", &hdrl));
        body.extend_from_slice(&riff_chunk(b"LIST", &movi));
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(&body);
        out
    }

    #[test]
    fn gif_probe_and_frames() {
        let bytes = hex(TWO_FRAME_GIF);
        let info = probe_bytes(&bytes, "clip.gif").unwrap();
        assert_eq!((info.width, info.height, info.num_frames), (2, 2, 2));
        assert!((info.frame_rate - 10.0).abs() < 1e-6);
        assert!((info.duration - 0.2).abs() < 1e-6);
        let (first, w, h) = frame_from_bytes(&bytes, "clip.gif", 1).unwrap();
        assert_eq!((w, h), (2, 2));
        assert_eq!(&first[0..3], &[255, 0, 0]);
        let (second, _, _) = frame_from_bytes(&bytes, "clip.gif", 2).unwrap();
        assert_eq!(&second[0..3], &[0, 255, 0]);
    }

    #[test]
    fn avi_probe_and_frames() {
        let bytes = two_frame_avi();
        let info = probe_bytes(&bytes, "clip.avi").unwrap();
        assert_eq!((info.width, info.height, info.num_frames), (2, 2, 2));
        assert!((info.frame_rate - 20.0).abs() < 1e-6);
        let (first, w, h) = frame_from_bytes(&bytes, "clip.avi", 1).unwrap();
        assert_eq!((w, h), (2, 2));
        assert_eq!(&first[0..3], &[255, 0, 0]);
        let (second, _, _) = frame_from_bytes(&bytes, "clip.avi", 2).unwrap();
        assert_eq!(&second[0..3], &[0, 255, 0]);
    }

    #[test]
    fn unsupported_container_is_invalid_file_id() {
        let err = probe_bytes(b"not a video file at all", "clip.mp4").unwrap_err();
        assert_eq!(err.to_exception().identifier, "Adytum:InvalidFileId");
    }

    fn frame_from_bytes(
        bytes: &[u8],
        path: &str,
        index: usize,
    ) -> Result<(Vec<u8>, usize, usize), AdytumError> {
        let info = probe_bytes(bytes, path)?;
        if index == 0 || index > info.num_frames {
            return Err(vid_err("frame index out of range"));
        }
        if info.format == "gif" {
            Ok((
                gif_frame_bytes(bytes, index - 1, &info)?,
                info.width,
                info.height,
            ))
        } else {
            Ok((
                avi_frame_bytes(bytes, index - 1, &info)?,
                info.width,
                info.height,
            ))
        }
    }
}
