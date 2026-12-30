//! WAV (RIFF/PCM) audio IO builtins: `audioread` and `audiowrite`.

use adytum_core::{AdytumError, Dims, NumericArray, Value, rt_error};

fn text_arg(v: &Value, name: &str) -> Result<String, AdytumError> {
    match v {
        Value::Char(a) => Ok(a.as_string()),
        Value::String(a) if a.numel() == 1 => Ok(a.data()[0].clone()),
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            format!("{name}: expected a char or string scalar"),
        )),
    }
}

fn real_data(v: &Value, name: &str) -> Result<(Dims, Vec<f64>), AdytumError> {
    match v {
        Value::Double(a) => Ok((a.dims().clone(), a.data().to_vec())),
        Value::Single(a) => Ok((
            a.dims().clone(),
            a.data().iter().map(|&x| x as f64).collect(),
        )),
        Value::Int(a) => Ok((
            a.dims().clone(),
            a.data().iter().map(|&x| x as f64).collect(),
        )),
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            format!("{name}: expected a real numeric array"),
        )),
    }
}

fn le_u16(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

fn le_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// Builtin `audioread(file)` / `[y, Fs] = audioread(file)` for WAV files
/// (PCM 8/16/24-bit, IEEE float32; samples are in [-1, 1]).
pub fn audioread(args: &[Value], nout: usize) -> Result<Vec<Value>, AdytumError> {
    let filename = text_arg(
        args.first().ok_or_else(|| {
            rt_error(
                "Adytum:InvalidCall",
                "audioread: not enough input arguments",
            )
        })?,
        "audioread",
    )?;
    let bytes = std::fs::read(&filename).map_err(|_| {
        rt_error(
            "Adytum:FileNotFound",
            format!("audioread: cannot open '{filename}'"),
        )
    })?;
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(rt_error(
            "Adytum:Unsupported",
            "audioread: only WAV (RIFF/WAVE) files are supported",
        ));
    }
    let mut pos = 12usize;
    let mut format = 0u16;
    let mut channels = 0u16;
    let mut rate = 0u32;
    let mut bits = 0u16;
    let mut data_range: Option<(usize, usize)> = None;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = le_u32(&bytes[pos + 4..pos + 8]) as usize;
        let start = pos + 8;
        let end = start.saturating_add(size).min(bytes.len());
        if id == b"fmt " && end >= start + 16 {
            format = le_u16(&bytes[start..start + 2]);
            channels = le_u16(&bytes[start + 2..start + 4]);
            rate = le_u32(&bytes[start + 4..start + 8]);
            bits = le_u16(&bytes[start + 14..start + 16]);
        } else if id == b"data" && data_range.is_none() {
            data_range = Some((start, end));
        }
        pos = start + size + (size & 1);
        if pos > bytes.len() {
            break;
        }
    }
    let (ds, de) = data_range
        .ok_or_else(|| rt_error("Adytum:InvalidArgument", "audioread: WAV has no data chunk"))?;
    if channels == 0 || rate == 0 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "audioread: WAV has an invalid format chunk",
        ));
    }
    if format != 1 && format != 3 {
        return Err(rt_error(
            "Adytum:Unsupported",
            "audioread: only PCM and IEEE float WAV are supported",
        ));
    }
    let bytes_per = (bits / 8) as usize;
    if bytes_per == 0 || (bits != 8 && bits != 16 && bits != 24 && bits != 32) {
        return Err(rt_error(
            "Adytum:Unsupported",
            "audioread: unsupported WAV bit depth",
        ));
    }
    if bits == 32 && format == 1 {
        return Err(rt_error(
            "Adytum:Unsupported",
            "audioread: 32-bit integer PCM is not supported",
        ));
    }
    let ch = channels as usize;
    let step = bytes_per * ch;
    if step == 0 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "audioread: bad frame size",
        ));
    }
    let frames = (de - ds) / step;
    let mut out = vec![0.0f64; frames * ch];
    for f in 0..frames {
        for c in 0..ch {
            let off = ds + f * step + c * bytes_per;
            let v = if format == 3 {
                f32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
                    as f64
            } else if bits == 8 {
                (bytes[off] as f64 - 128.0) / 128.0
            } else if bits == 16 {
                i16::from_le_bytes([bytes[off], bytes[off + 1]]) as f64 / 32768.0
            } else {
                let b0 = bytes[off] as i32;
                let b1 = (bytes[off + 1] as i32) << 8;
                let b2 = (bytes[off + 2] as i32) << 16;
                let mut v = b0 | b1 | b2;
                if v >= 1 << 23 {
                    v -= 1 << 24;
                }
                v as f64 / 8_388_608.0
            };
            out[f + c * frames] = v;
        }
    }
    let y = Value::Double(NumericArray::from_column_major(
        Dims::matrix(frames, ch),
        out,
    ));
    if nout >= 2 {
        Ok(vec![y, Value::scalar(rate as f64)])
    } else {
        Ok(vec![y])
    }
}

/// Builtin `audiowrite(file, y, Fs, 'BitsPerSample', 16|24)`: writes PCM
/// 16-bit (default) or 24-bit WAV; y is frames x channels (or a vector).
pub fn audiowrite(args: &[Value]) -> Result<Value, AdytumError> {
    if args.len() < 3 {
        return Err(rt_error(
            "Adytum:InvalidCall",
            "audiowrite: expected (filename, y, Fs)",
        ));
    }
    let filename = text_arg(&args[0], "audiowrite")?;
    let (dims, samples) = real_data(&args[1], "audiowrite")?;
    let fs = match &args[2] {
        Value::Double(a) => a.data().first().copied().unwrap_or(0.0),
        Value::Int(a) => a.data().first().copied().unwrap_or(0) as f64,
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "audiowrite: Fs must be numeric",
            ));
        }
    };
    if !(fs.is_finite() && fs > 0.0) {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "audiowrite: Fs must be positive",
        ));
    }
    let mut bits = 16u16;
    let mut i = 3usize;
    while i < args.len() {
        let key = text_arg(&args[i], "audiowrite")?.to_ascii_lowercase();
        if key == "bitspersample" && i + 1 < args.len() {
            bits = match &args[i + 1] {
                Value::Double(a) => a.data().first().copied().unwrap_or(16.0) as u16,
                Value::Int(a) => a.data().first().copied().unwrap_or(16) as u16,
                _ => 16,
            };
            i += 2;
            continue;
        }
        return Err(rt_error(
            "Adytum:InvalidProperty",
            format!("audiowrite: unknown option '{}'", key),
        ));
    }
    if bits != 16 && bits != 24 {
        return Err(rt_error(
            "Adytum:Unsupported",
            "audiowrite: BitsPerSample must be 16 or 24",
        ));
    }
    let (frames, ch) = if dims.rows() == 1 && dims.cols() > 1 {
        (dims.cols(), 1usize)
    } else {
        (dims.rows(), dims.cols())
    };
    if frames == 0 || ch == 0 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "audiowrite: y must not be empty",
        ));
    }
    let bps = (bits / 8) as usize;
    let data_bytes = frames * ch * bps;
    let mut out = Vec::with_capacity(44 + data_bytes);
    let mut riff_size = 36u32 + data_bytes as u32;
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&(ch as u16).to_le_bytes());
    out.extend_from_slice(&(fs.round() as u32).to_le_bytes());
    let byte_rate = fs.round() as u32 * ch as u32 * bps as u32;
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&((ch * bps) as u16).to_le_bytes());
    out.extend_from_slice(&bits.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_bytes as u32).to_le_bytes());
    for f in 0..frames {
        for c in 0..ch {
            let v = if dims.rows() == 1 && dims.cols() > 1 {
                samples[f]
            } else {
                samples[f + c * frames]
            };
            let v = if v.is_finite() { v } else { 0.0 };
            if bits == 16 {
                let s = (v * 32768.0).round().clamp(-32768.0, 32767.0) as i16;
                out.extend_from_slice(&s.to_le_bytes());
            } else {
                let s = (v * 8_388_608.0).round().clamp(-8_388_608.0, 8_388_607.0) as i32;
                out.push((s & 0xff) as u8);
                out.push(((s >> 8) & 0xff) as u8);
                out.push(((s >> 16) & 0xff) as u8);
            }
        }
    }
    let _ = &mut riff_size;
    std::fs::write(&filename, &out).map_err(|e| {
        rt_error(
            "Adytum:FileWrite",
            format!("audiowrite: cannot write '{filename}': {e}"),
        )
    })?;
    Ok(Value::empty_double())
}
