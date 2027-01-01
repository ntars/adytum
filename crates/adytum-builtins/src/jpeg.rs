//! Self-authored baseline JPEG encoder/decoder (sequential DCT, Huffman).
//!
//! Supports 8-bit grayscale and RGB images. The encoder uses 4:4:4 sampling
//! (1x1 for every component) and quality-scaled quantization tables; the
//! decoder reads the DQT/SOF0/DHT/SOS segments and supports arbitrary
//! sampling factors by nearest-neighbour upsampling.

use adytum_core::{AdytumError, rt_error};

/// Decoded JPEG image samples and dimensions.
pub struct JpegImage {
    /// Image width in pixels.
    pub width: usize,
    /// Image height in pixels.
    pub height: usize,
    /// Number of channels (1 grayscale, 3 RGB).
    pub channels: usize,
    /// Row-major interleaved samples (0..=255).
    pub pixels: Vec<u8>,
}

const ZIGZAG: [(usize, usize); 64] = [
    (0, 0),
    (0, 1),
    (1, 0),
    (2, 0),
    (1, 1),
    (0, 2),
    (0, 3),
    (1, 2),
    (2, 1),
    (3, 0),
    (4, 0),
    (3, 1),
    (2, 2),
    (1, 3),
    (0, 4),
    (0, 5),
    (1, 4),
    (2, 3),
    (3, 2),
    (4, 1),
    (5, 0),
    (6, 0),
    (5, 1),
    (4, 2),
    (3, 3),
    (2, 4),
    (1, 5),
    (0, 6),
    (0, 7),
    (1, 6),
    (2, 5),
    (3, 4),
    (4, 3),
    (5, 2),
    (6, 1),
    (7, 0),
    (7, 1),
    (6, 2),
    (5, 3),
    (4, 4),
    (3, 5),
    (2, 6),
    (1, 7),
    (2, 7),
    (3, 6),
    (4, 5),
    (5, 4),
    (6, 3),
    (7, 2),
    (7, 3),
    (6, 4),
    (5, 5),
    (4, 6),
    (3, 7),
    (4, 7),
    (5, 6),
    (6, 5),
    (7, 4),
    (7, 5),
    (6, 6),
    (5, 7),
    (6, 7),
    (7, 6),
    (7, 7),
];

// Standard JPEG Annex K Huffman tables.
const DC_LUM_BITS: [u8; 16] = [0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0];
const DC_LUM_VALS: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const DC_CHR_BITS: [u8; 16] = [0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0];
const DC_CHR_VALS: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const AC_LUM_BITS: [u8; 16] = [0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 125];
const AC_LUM_VALS: [u8; 162] = [
    0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21, 0x31, 0x41, 0x06, 0x13, 0x51, 0x61, 0x07,
    0x22, 0x71, 0x14, 0x32, 0x81, 0x91, 0xa1, 0x08, 0x23, 0x42, 0xb1, 0xc1, 0x15, 0x52, 0xd1, 0xf0,
    0x24, 0x33, 0x62, 0x72, 0x82, 0x09, 0x0a, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x25, 0x26, 0x27, 0x28,
    0x29, 0x2a, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49,
    0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69,
    0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89,
    0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7,
    0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3, 0xc4, 0xc5,
    0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe1, 0xe2,
    0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8,
    0xf9, 0xfa,
];
const AC_CHR_BITS: [u8; 16] = [0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 119];
const AC_CHR_VALS: [u8; 162] = [
    0x00, 0x01, 0x02, 0x03, 0x11, 0x04, 0x05, 0x21, 0x31, 0x06, 0x12, 0x41, 0x51, 0x07, 0x61, 0x71,
    0x13, 0x22, 0x32, 0x81, 0x08, 0x14, 0x42, 0x91, 0xa1, 0xb1, 0xc1, 0x09, 0x23, 0x33, 0x52, 0xf0,
    0x15, 0x62, 0x72, 0xd1, 0x0a, 0x16, 0x24, 0x34, 0xe1, 0x25, 0xf1, 0x17, 0x18, 0x19, 0x1a, 0x26,
    0x27, 0x28, 0x29, 0x2a, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48,
    0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68,
    0x69, 0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87,
    0x88, 0x89, 0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5,
    0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3,
    0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda,
    0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8,
    0xf9, 0xfa,
];

const BASE_LUMA_Q: [u8; 64] = [
    16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55, 14, 13, 16, 24, 40, 57, 69, 56,
    14, 17, 22, 29, 51, 87, 80, 62, 18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113,
    92, 49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112, 100, 103, 99,
];
const BASE_CHROMA_Q: [u8; 64] = [
    17, 18, 24, 47, 99, 99, 99, 99, 18, 21, 26, 66, 99, 99, 99, 99, 24, 26, 56, 99, 99, 99, 99, 99,
    47, 66, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
];

fn scaled_quant_table(base: &[u8; 64], quality: i64) -> [u8; 64] {
    let q = quality.clamp(1, 100);
    let scale = if q < 50 { 5000 / q } else { 200 - 2 * q };
    let mut out = [0u8; 64];
    for i in 0..64 {
        let v = (base[i] as i64 * scale + 50) / 100;
        out[i] = v.clamp(1, 255) as u8;
    }
    out
}

fn encode_table(bits: &[u8; 16], vals: &[u8]) -> [Option<(u16, u8)>; 256] {
    let mut table = [None; 256];
    let mut code = 0u32;
    let mut k = 0usize;
    for len in 1..=16u8 {
        for _ in 0..bits[(len - 1) as usize] {
            let sym = vals[k] as usize;
            table[sym] = Some((code as u16, len));
            k += 1;
            code += 1;
        }
        code <<= 1;
    }
    table
}

struct HuffDec {
    codes: std::collections::HashMap<(u8, u16), u8>,
}

fn decode_table(bits: &[u8], vals: &[u8]) -> HuffDec {
    let mut codes = std::collections::HashMap::new();
    let mut code = 0u32;
    let mut k = 0usize;
    for len in 1..=16u8 {
        let count = *bits.get((len - 1) as usize).unwrap_or(&0);
        for _ in 0..count {
            if let Some(&sym) = vals.get(k) {
                codes.insert((len, code as u16), sym);
            }
            k += 1;
            code += 1;
        }
        code <<= 1;
    }
    HuffDec { codes }
}

struct BitWriter {
    out: Vec<u8>,
    cur: u8,
    nbits: u8,
}

impl BitWriter {
    fn new() -> Self {
        Self {
            out: Vec::new(),
            cur: 0,
            nbits: 0,
        }
    }
    fn bit(&mut self, b: u8) {
        self.cur = (self.cur << 1) | (b & 1);
        self.nbits += 1;
        if self.nbits == 8 {
            self.out.push(self.cur);
            if self.cur == 0xFF {
                self.out.push(0);
            }
            self.cur = 0;
            self.nbits = 0;
        }
    }
    fn bits(&mut self, val: u32, n: u8) {
        for i in (0..n).rev() {
            self.bit(((val >> i) & 1) as u8);
        }
    }
    fn finish(mut self) -> Vec<u8> {
        if self.nbits > 0 {
            let b = self.cur << (8 - self.nbits);
            self.out.push(b);
            if b == 0xFF {
                self.out.push(0);
            }
        }
        self.out
    }
}

fn category(v: i32) -> u8 {
    let a = v.unsigned_abs();
    if a == 0 {
        0
    } else {
        (32 - a.leading_zeros()) as u8
    }
}

fn amplitude_bits(v: i32, cat: u8) -> u32 {
    if v >= 0 {
        v as u32
    } else {
        (v + (1 << cat) - 1) as u32
    }
}

fn cosine_table() -> [[f64; 8]; 8] {
    let mut c = [[0.0f64; 8]; 8];
    for (u, row) in c.iter_mut().enumerate() {
        let cu = if u == 0 { 1.0 / 2.0f64.sqrt() } else { 1.0 };
        for (x, slot) in row.iter_mut().enumerate() {
            *slot = cu * (((2 * x + 1) as f64 * u as f64 * std::f64::consts::PI) / 16.0).cos();
        }
    }
    c
}

fn fdct(block: &[f64; 64], cos: &[[f64; 8]; 8]) -> [f64; 64] {
    let mut out = [0.0f64; 64];
    for v in 0..8 {
        for u in 0..8 {
            let mut sum = 0.0;
            for y in 0..8 {
                for x in 0..8 {
                    sum += block[y * 8 + x] * cos[u][x] * cos[v][y];
                }
            }
            out[v * 8 + u] = 0.25 * sum;
        }
    }
    out
}

fn idct(block: &[f64; 64], cos: &[[f64; 8]; 8]) -> [f64; 64] {
    let mut out = [0.0f64; 64];
    for y in 0..8 {
        for x in 0..8 {
            let mut sum = 0.0;
            for v in 0..8 {
                for u in 0..8 {
                    sum += block[v * 8 + u] * cos[u][x] * cos[v][y];
                }
            }
            out[y * 8 + x] = 0.25 * sum;
        }
    }
    out
}

fn push_segment(out: &mut Vec<u8>, marker: u8, data: &[u8]) {
    out.push(0xFF);
    out.push(marker);
    let len = (data.len() + 2) as u16;
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(data);
}

fn push_dht(out: &mut Vec<u8>, class_id: u8, bits: &[u8; 16], vals: &[u8]) {
    let mut seg = Vec::with_capacity(17 + vals.len());
    seg.push(class_id);
    seg.extend_from_slice(bits);
    seg.extend_from_slice(vals);
    push_segment(out, 0xC4, &seg);
}

/// Encodes grayscale (channels=1) or RGB (channels=3) column-major samples
/// (0..=255) as a baseline JPEG.
pub fn encode(
    width: usize,
    height: usize,
    channels: usize,
    data: &[f64],
    quality: i64,
) -> Result<Vec<u8>, AdytumError> {
    if width == 0 || height == 0 {
        return Err(rt_error("Adytum:ImageFormat", "imwrite: empty image"));
    }
    if channels != 1 && channels != 3 {
        return Err(rt_error(
            "Adytum:ImageFormat",
            "imwrite: JPEG supports 1 or 3 channels",
        ));
    }
    let pw = width.div_ceil(8) * 8;
    let ph = height.div_ceil(8) * 8;
    let ncomp = channels;
    let mut planes: Vec<Vec<f64>> = vec![vec![0.0; pw * ph]; ncomp];
    for r in 0..ph {
        let sr = r.min(height - 1);
        for c in 0..pw {
            let sc = c.min(width - 1);
            if channels == 1 {
                let v = data[sc * height + sr];
                planes[0][r * pw + c] = v.clamp(0.0, 255.0) - 128.0;
            } else {
                let base = sr + sc * height;
                let rr = data[base];
                let gg = data[base + height * width];
                let bb = data[base + 2 * height * width];
                let y = 0.299 * rr + 0.587 * gg + 0.114 * bb - 128.0;
                let cb = -0.168736 * rr - 0.331264 * gg + 0.5 * bb;
                let cr = 0.5 * rr - 0.418688 * gg - 0.081312 * bb;
                planes[0][r * pw + c] = y;
                planes[1][r * pw + c] = cb;
                planes[2][r * pw + c] = cr;
            }
        }
    }
    let cos = cosine_table();
    let q_luma = scaled_quant_table(&BASE_LUMA_Q, quality);
    let q_chroma = scaled_quant_table(&BASE_CHROMA_Q, quality);
    let dc_lum = encode_table(&DC_LUM_BITS, &DC_LUM_VALS);
    let ac_lum = encode_table(&AC_LUM_BITS, &AC_LUM_VALS);
    let dc_chr = encode_table(&DC_CHR_BITS, &DC_CHR_VALS);
    let ac_chr = encode_table(&AC_CHR_BITS, &AC_CHR_VALS);
    let mut bw = BitWriter::new();
    let mut prev_dc = [0i32; 3];
    let mcu_x = pw / 8;
    let mcu_y = ph / 8;
    for my in 0..mcu_y {
        for mx in 0..mcu_x {
            for comp in 0..ncomp {
                let mut block = [0.0f64; 64];
                for y in 0..8 {
                    for x in 0..8 {
                        block[y * 8 + x] = planes[comp][(my * 8 + y) * pw + (mx * 8 + x)];
                    }
                }
                let coeff = fdct(&block, &cos);
                let mut q = [0i32; 64];
                let qt = if comp == 0 { &q_luma } else { &q_chroma };
                for z in 0..64 {
                    let (r, c) = ZIGZAG[z];
                    q[z] = (coeff[r * 8 + c] / qt[z] as f64).round() as i32;
                }
                let (dct, act) = if comp == 0 {
                    (&dc_lum, &ac_lum)
                } else {
                    (&dc_chr, &ac_chr)
                };
                let diff = q[0] - prev_dc[comp];
                prev_dc[comp] = q[0];
                let cat = category(diff);
                if let Some((code, len)) = dct[cat as usize] {
                    bw.bits(code as u32, len);
                    if cat > 0 {
                        bw.bits(amplitude_bits(diff, cat), cat);
                    }
                }
                let mut run = 0i32;
                for &val in q.iter().skip(1) {
                    if val == 0 {
                        run += 1;
                        continue;
                    }
                    while run > 15 {
                        if let Some((code, len)) = act[0xF0] {
                            bw.bits(code as u32, len);
                        }
                        run -= 16;
                    }
                    let acat = category(val);
                    let sym = ((run as usize) << 4) | acat as usize;
                    if let Some((code, len)) = act[sym] {
                        bw.bits(code as u32, len);
                        bw.bits(amplitude_bits(val, acat), acat);
                    }
                    run = 0;
                }
                if run > 0 {
                    if let Some((code, len)) = act[0x00] {
                        bw.bits(code as u32, len);
                    }
                }
            }
        }
    }
    let scan = bw.finish();
    let mut out = Vec::new();
    out.extend_from_slice(&[0xFF, 0xD8]); // SOI
    // APP0 JFIF
    let app0 = [b'J', b'F', b'I', b'F', 0, 1, 1, 0, 0, 1, 0, 1, 0, 0];
    push_segment(&mut out, 0xE0, &app0);
    // DQT: scaled quantization tables in zigzag order.
    let mut dqt = Vec::new();
    dqt.push(0x00);
    dqt.extend_from_slice(&q_luma);
    if ncomp == 3 {
        dqt.push(0x01);
        dqt.extend_from_slice(&q_chroma);
    }
    push_segment(&mut out, 0xDB, &dqt);
    // SOF0
    let mut sof = Vec::new();
    sof.push(8);
    sof.extend_from_slice(&(height as u16).to_be_bytes());
    sof.extend_from_slice(&(width as u16).to_be_bytes());
    sof.push(ncomp as u8);
    for comp in 0..ncomp {
        sof.push((comp + 1) as u8);
        sof.push(0x11);
        sof.push(if comp == 0 { 0 } else { 1 });
    }
    push_segment(&mut out, 0xC0, &sof);
    // DHT
    push_dht(&mut out, 0x00, &DC_LUM_BITS, &DC_LUM_VALS);
    push_dht(&mut out, 0x10, &AC_LUM_BITS, &AC_LUM_VALS);
    if ncomp == 3 {
        push_dht(&mut out, 0x01, &DC_CHR_BITS, &DC_CHR_VALS);
        push_dht(&mut out, 0x11, &AC_CHR_BITS, &AC_CHR_VALS);
    }
    // SOS
    let mut sos = Vec::new();
    sos.push(ncomp as u8);
    for comp in 0..ncomp {
        sos.push((comp + 1) as u8);
        sos.push(if comp == 0 { 0x00 } else { 0x11 });
    }
    sos.extend_from_slice(&[0, 63, 0]);
    push_segment(&mut out, 0xDA, &sos);
    out.extend_from_slice(&scan);
    out.extend_from_slice(&[0xFF, 0xD9]);
    Ok(out)
}

struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    cur: u8,
    nbits: u8,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            cur: 0,
            nbits: 0,
        }
    }
    fn next_bit(&mut self) -> Option<u8> {
        if self.nbits == 0 {
            if self.pos >= self.data.len() {
                return None;
            }
            let b = self.data[self.pos];
            self.pos += 1;
            if b == 0xFF {
                if self.pos < self.data.len() && self.data[self.pos] == 0x00 {
                    self.pos += 1;
                } else {
                    return None;
                }
            }
            self.cur = b;
            self.nbits = 8;
        }
        self.nbits -= 1;
        Some((self.cur >> self.nbits) & 1)
    }
    fn bits(&mut self, n: u8) -> Option<u32> {
        let mut v = 0u32;
        for _ in 0..n {
            v = (v << 1) | self.next_bit()? as u32;
        }
        Some(v)
    }
    fn decode(&mut self, table: &HuffDec) -> Option<u8> {
        let mut code = 0u16;
        for len in 1..=16u8 {
            let bit = self.next_bit()? as u16;
            code = (code << 1) | bit;
            if let Some(&sym) = table.codes.get(&(len, code)) {
                return Some(sym);
            }
        }
        None
    }
    fn receive(&mut self, n: u8) -> Option<i32> {
        if n == 0 {
            return Some(0);
        }
        let v = self.bits(n)? as i32;
        if v < (1 << (n - 1)) {
            Some(v - (1 << n) + 1)
        } else {
            Some(v)
        }
    }
}

fn be16(b: &[u8], off: usize) -> usize {
    ((b[off] as usize) << 8) | b[off + 1] as usize
}

/// Decodes a baseline JPEG file.
pub fn decode(bytes: &[u8]) -> Result<JpegImage, AdytumError> {
    if bytes.len() < 2 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return Err(rt_error("Adytum:ImageFormat", "jpeg: missing SOI marker"));
    }
    let mut pos = 2usize;
    let mut quant: Vec<[f64; 64]> = vec![[1.0; 64]; 4];
    let mut width = 0usize;
    let mut height = 0usize;
    let mut comps: Vec<(u8, usize, usize, usize)> = Vec::new();
    let mut dc_tables: Vec<Option<HuffDec>> = (0..4).map(|_| None).collect();
    let mut ac_tables: Vec<Option<HuffDec>> = (0..4).map(|_| None).collect();
    let mut scan_tables: Vec<(usize, usize, usize)> = Vec::new();
    let mut scan_start = 0usize;
    let mut precision = 8u8;
    while pos + 2 <= bytes.len() {
        if bytes[pos] != 0xFF {
            return Err(rt_error("Adytum:ImageFormat", "jpeg: bad marker"));
        }
        let marker = bytes[pos + 1];
        pos += 2;
        if marker == 0xD9 {
            break;
        }
        if marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        if pos + 2 > bytes.len() {
            return Err(rt_error("Adytum:ImageFormat", "jpeg: truncated segment"));
        }
        let seglen = be16(bytes, pos);
        if seglen < 2 || pos + seglen > bytes.len() {
            return Err(rt_error("Adytum:ImageFormat", "jpeg: bad segment length"));
        }
        let seg = &bytes[pos + 2..pos + seglen];
        pos += seglen;
        match marker {
            0xDB => {
                let mut i = 0usize;
                while i < seg.len() {
                    let pq = seg[i] >> 4;
                    let tq = (seg[i] & 15) as usize;
                    i += 1;
                    if tq >= quant.len() {
                        break;
                    }
                    for slot in quant[tq].iter_mut() {
                        let v = if pq == 0 {
                            if i < seg.len() {
                                let x = seg[i] as f64;
                                i += 1;
                                x
                            } else {
                                1.0
                            }
                        } else if i + 1 < seg.len() {
                            let x = be16(seg, i) as f64;
                            i += 2;
                            x
                        } else {
                            i += 2;
                            1.0
                        };
                        *slot = v;
                    }
                }
            }
            0xC0 | 0xC1 => {
                if seg.len() < 6 {
                    return Err(rt_error("Adytum:ImageFormat", "jpeg: bad SOF"));
                }
                precision = seg[0];
                height = be16(seg, 1);
                width = be16(seg, 3);
                let nc = seg[5] as usize;
                comps.clear();
                for i in 0..nc {
                    if 6 + 3 * i + 2 < seg.len() {
                        let id = seg[6 + 3 * i];
                        let hv = seg[7 + 3 * i];
                        let qid = seg[8 + 3 * i] as usize;
                        let h = (hv >> 4).max(1) as usize;
                        let v = (hv & 15).max(1) as usize;
                        comps.push((id, h, v, qid.min(3)));
                    }
                }
            }
            0xC4 => {
                let mut i = 0usize;
                while i + 17 <= seg.len() {
                    let tc = seg[i] >> 4;
                    let th = (seg[i] & 15) as usize;
                    let bits = &seg[i + 1..i + 17];
                    let total: usize = bits.iter().map(|&b| b as usize).sum();
                    if i + 17 + total > seg.len() {
                        break;
                    }
                    let vals = &seg[i + 17..i + 17 + total];
                    let table = decode_table(bits, vals);
                    if th < 4 {
                        if tc == 0 {
                            dc_tables[th] = Some(table);
                        } else {
                            ac_tables[th] = Some(table);
                        }
                    }
                    i += 17 + total;
                }
            }
            0xDA => {
                if seg.is_empty() {
                    return Err(rt_error("Adytum:ImageFormat", "jpeg: bad SOS"));
                }
                let ns = seg[0] as usize;
                scan_tables.clear();
                for i in 0..ns {
                    if 1 + 2 * i + 1 < seg.len() {
                        let cid = seg[1 + 2 * i];
                        let t = seg[2 + 2 * i];
                        let dct = (t >> 4) as usize;
                        let act = (t & 15) as usize;
                        let comp_idx = comps
                            .iter()
                            .position(|c| c.0 == cid)
                            .unwrap_or(i.min(comps.len().saturating_sub(1)));
                        scan_tables.push((comp_idx, dct.min(3), act.min(3)));
                    }
                }
                scan_start = pos;
                break;
            }
            _ => {}
        }
    }
    if width == 0 || height == 0 || comps.is_empty() {
        return Err(rt_error("Adytum:ImageFormat", "jpeg: missing frame header"));
    }
    if precision != 8 {
        return Err(rt_error(
            "Adytum:ImageFormat",
            "jpeg: only 8-bit precision is supported",
        ));
    }
    let max_h = comps.iter().map(|c| c.1).max().unwrap_or(1);
    let max_v = comps.iter().map(|c| c.2).max().unwrap_or(1);
    let mcu_cols = width.div_ceil(8 * max_h);
    let mcu_rows = height.div_ceil(8 * max_v);
    let mut planes: Vec<Vec<u8>> = Vec::new();
    let mut plane_w: Vec<usize> = Vec::new();
    let mut plane_h: Vec<usize> = Vec::new();
    for c in &comps {
        let pw = mcu_cols * 8 * c.1;
        let ph = mcu_rows * 8 * c.2;
        plane_w.push(pw);
        plane_h.push(ph);
        planes.push(vec![0u8; pw * ph]);
    }
    let cos = cosine_table();
    let scan = &bytes[scan_start.min(bytes.len())..];
    let mut br = BitReader::new(scan);
    let mut dc_pred = vec![0i32; comps.len()];
    for my in 0..mcu_rows {
        for mx in 0..mcu_cols {
            for &(ci, dct, act) in &scan_tables {
                let (_, h, v, _) = comps[ci];
                let dc_table = dc_tables[dct]
                    .as_ref()
                    .ok_or_else(|| rt_error("Adytum:ImageFormat", "jpeg: missing DC table"))?;
                let ac_table = ac_tables[act]
                    .as_ref()
                    .ok_or_else(|| rt_error("Adytum:ImageFormat", "jpeg: missing AC table"))?;
                for by in 0..v {
                    for bx in 0..h {
                        let dc_sym = br
                            .decode(dc_table)
                            .ok_or_else(|| rt_error("Adytum:ImageFormat", "jpeg: truncated DC"))?;
                        let diff = br.receive(dc_sym).ok_or_else(|| {
                            rt_error("Adytum:ImageFormat", "jpeg: truncated DC bits")
                        })?;
                        dc_pred[ci] += diff;
                        let q = &quant[comps[ci].3];
                        let mut coeff = [0.0f64; 64];
                        coeff[0] = dc_pred[ci] as f64 * q[0];
                        let mut k = 1usize;
                        while k < 64 {
                            let rs = br.decode(ac_table).ok_or_else(|| {
                                rt_error("Adytum:ImageFormat", "jpeg: truncated AC")
                            })? as usize;
                            let r = rs >> 4;
                            let s = rs & 15;
                            if s == 0 {
                                if r == 15 {
                                    k += 16;
                                    continue;
                                }
                                break;
                            }
                            k += r;
                            if k >= 64 {
                                break;
                            }
                            let val = br.receive(s as u8).ok_or_else(|| {
                                rt_error("Adytum:ImageFormat", "jpeg: truncated AC bits")
                            })?;
                            coeff[k] = val as f64 * q[k];
                            k += 1;
                        }
                        let mut block = [0.0f64; 64];
                        for z in 0..64 {
                            let (r, c) = ZIGZAG[z];
                            block[r * 8 + c] = coeff[z];
                        }
                        let samples = idct(&block, &cos);
                        let base_x = (mx * h + bx) * 8;
                        let base_y = (my * v + by) * 8;
                        let pw = plane_w[ci];
                        let ph = plane_h[ci];
                        for y in 0..8 {
                            for x in 0..8 {
                                let px = base_x + x;
                                let py = base_y + y;
                                if px < pw && py < ph {
                                    let val =
                                        (samples[y * 8 + x] + 128.0).round().clamp(0.0, 255.0);
                                    planes[ci][py * pw + px] = val as u8;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let channels = if comps.len() == 1 { 1 } else { 3 };
    let mut full: Vec<Vec<u8>> = Vec::with_capacity(comps.len());
    for ci in 0..comps.len() {
        let mut plane_full = vec![0u8; width * height];
        let pw = plane_w[ci];
        let ph = plane_h[ci];
        let hs = comps[ci].1;
        let vs = comps[ci].2;
        for y in 0..height {
            let sy = (y * vs / max_v).min(ph.saturating_sub(1));
            for x in 0..width {
                let sx = (x * hs / max_h).min(pw.saturating_sub(1));
                plane_full[y * width + x] = planes[ci][sy * pw + sx];
            }
        }
        full.push(plane_full);
    }
    let mut pixels = vec![0u8; width * height * channels];
    if channels == 1 {
        pixels.copy_from_slice(&full[0]);
    } else {
        for i in 0..width * height {
            let yv = full[0][i] as f64;
            let cb = full[1][i] as f64 - 128.0;
            let cr = full[2][i] as f64 - 128.0;
            let r = (yv + 1.402 * cr).round().clamp(0.0, 255.0) as u8;
            let g = (yv - 0.344136 * cb - 0.714136 * cr)
                .round()
                .clamp(0.0, 255.0) as u8;
            let b = (yv + 1.772 * cb).round().clamp(0.0, 255.0) as u8;
            pixels[i * 3] = r;
            pixels[i * 3 + 1] = g;
            pixels[i * 3 + 2] = b;
        }
    }
    Ok(JpegImage {
        width,
        height,
        channels,
        pixels,
    })
}
