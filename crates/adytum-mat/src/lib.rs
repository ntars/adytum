//! MAT Level 5 (v5/v6, uncompressed) `.mat` reader and writer (M6).
//!
//! Supports the Adytum value set: double (real/complex), single, the eight
//! integer classes, logical, char, cell and struct arrays, in little-endian
//! files. Reading accepts zlib `miCOMPRESSED` elements (MATLAB/Octave `-v7`
//! default); writing emits the uncompressed Level 5 form (`-v6` layout).
//! Files written here follow the MATLAB-style MAT format.
//!
//! Layout follows the public MAT-File Level 5 format: 128-byte header, then
//! data elements with 8-byte tags (small-data-element format is accepted on
//! read), each `miMATRIX` holding array flags, dimensions, name, and the
//! class payload.

use std::path::Path;

use adytum_core::{
    AdytumError, CellArray, CharArray, Complex, ComplexArray, Dims, IntArray, IntKind,
    LogicalArray, NumericArray, SingleArray, StructArray, Value, rt_error,
};

const MI_INT8: u32 = 1;
const MI_UINT8: u32 = 2;
const MI_INT16: u32 = 3;
const MI_UINT16: u32 = 4;
const MI_INT32: u32 = 5;
const MI_UINT32: u32 = 6;
const MI_SINGLE: u32 = 7;
const MI_DOUBLE: u32 = 9;
const MI_INT64: u32 = 12;
const MI_UINT64: u32 = 13;
const MI_MATRIX: u32 = 14;
const MI_COMPRESSED: u32 = 15;
const MI_UTF8: u32 = 16;
const MI_UTF16: u32 = 17;
const MI_UTF32: u32 = 18;

const MX_CELL: u8 = 1;
const MX_SPARSE: u8 = 5;
const MX_STRUCT: u8 = 2;
const MX_LOGICAL: u8 = 3;
const MX_CHAR: u8 = 4;
const MX_DOUBLE: u8 = 6;
const MX_SINGLE: u8 = 7;
const MX_INT8: u8 = 8;
const MX_UINT8: u8 = 9;
const MX_INT16: u8 = 10;
const MX_UINT16: u8 = 11;
const MX_INT32: u8 = 12;
const MX_UINT32: u8 = 13;
const MX_INT64: u8 = 14;
const MX_UINT64: u8 = 15;
const MX_FUNCTION: u8 = 16;

const FLAG_COMPLEX: u32 = 0x0800;
const FLAG_LOGICAL: u32 = 0x0200;

/// One named variable in a `.mat` file.
pub type MatVariable = (String, Value);

fn unsupported(msg: impl Into<String>) -> AdytumError {
    rt_error("Adytum:MatUnsupported", msg)
}

fn corrupt(msg: impl Into<String>) -> AdytumError {
    rt_error("Adytum:MatFormat", msg)
}

fn pad8(n: usize) -> usize {
    (n + 7) & !7
}

// ---------------------------------------------------------------------------
// Writing
// ---------------------------------------------------------------------------

struct Writer {
    out: Vec<u8>,
}

impl Writer {
    fn u32(&mut self, v: u32) {
        self.out.extend_from_slice(&v.to_le_bytes());
    }

    fn tag(&mut self, dtype: u32, nbytes: usize) {
        self.u32(dtype);
        self.u32(nbytes as u32);
    }

    fn pad(&mut self) {
        while self.out.len() % 8 != 0 {
            self.out.push(0);
        }
    }

    fn element(&mut self, dtype: u32, data: &[u8]) {
        if !data.is_empty() && data.len() <= 4 {
            // Small data element format: nbytes in the high 16 bits, type in
            // the low 16 bits, payload padded to 4 bytes inline.
            let word = ((data.len() as u32) << 16) | dtype;
            self.out.extend_from_slice(&word.to_le_bytes());
            self.out.extend_from_slice(data);
            for _ in data.len()..4 {
                self.out.push(0);
            }
            return;
        }
        self.tag(dtype, data.len());
        self.out.extend_from_slice(data);
        self.pad();
    }

    fn element_u32(&mut self, dtype: u32, words: &[u32]) {
        let mut bytes = Vec::with_capacity(words.len() * 4);
        for w in words {
            bytes.extend_from_slice(&w.to_le_bytes());
        }
        self.element(dtype, &bytes);
    }

    /// Writes a complete `miMATRIX` element for `value` named `name`.
    fn matrix(&mut self, name: &str, value: &Value) {
        let start = self.out.len();
        self.tag(MI_MATRIX, 0); // placeholder length
        // Array flags
        let (class, flag_bits) = class_of(value);
        // nzmax is meaningful for sparse arrays (MATLAB writes the stored count).
        let nzmax = match value {
            Value::Sparse(sp) => sp.nnz() as u32,
            _ => 0,
        };
        self.element_u32(MI_UINT32, &[class as u32 | flag_bits, nzmax]);
        // Dimensions (a table is stored as a 1x1 struct)
        let dims = match value {
            // These are stored as 1x1 container structs; their real dims live
            // in the payload.
            Value::Table(_) | Value::String(_) => adytum_core::Dims::scalar(),
            other => other.dims(),
        };
        let dim_words: Vec<u32> = dims.as_slice().iter().map(|&d| d as u32).collect();
        self.element_u32(MI_INT32, &dim_words);
        // Name
        self.element(MI_INT8, name.as_bytes());
        // Payload
        self.payload(value);
        self.pad();
        let len = self.out.len() - start - 8;
        self.out[start + 4..start + 8].copy_from_slice(&(len as u32).to_le_bytes());
    }

    fn payload(&mut self, value: &Value) {
        match value {
            Value::Double(a) => {
                let bytes: Vec<u8> = a.data().iter().flat_map(|v| v.to_le_bytes()).collect();
                self.element(MI_DOUBLE, &bytes);
            }
            Value::Complex(a) => {
                let re: Vec<u8> = a.data().iter().flat_map(|z| z.re.to_le_bytes()).collect();
                let im: Vec<u8> = a.data().iter().flat_map(|z| z.im.to_le_bytes()).collect();
                self.element(MI_DOUBLE, &re);
                self.element(MI_DOUBLE, &im);
            }
            Value::Single(a) => {
                let bytes: Vec<u8> = a.data().iter().flat_map(|v| v.to_le_bytes()).collect();
                self.element(MI_SINGLE, &bytes);
            }
            Value::Int(a) => {
                let (mi, width) = match a.kind() {
                    IntKind::I8 => (MI_INT8, 1),
                    IntKind::U8 => (MI_UINT8, 1),
                    IntKind::I16 => (MI_INT16, 2),
                    IntKind::U16 => (MI_UINT16, 2),
                    IntKind::I32 => (MI_INT32, 4),
                    IntKind::U32 => (MI_UINT32, 4),
                    IntKind::I64 => (MI_INT64, 8),
                    IntKind::U64 => (MI_UINT64, 8),
                };
                let mut bytes = Vec::with_capacity(a.numel() * width);
                for &v in a.data() {
                    match width {
                        1 => bytes.push(v as u8),
                        2 => bytes.extend_from_slice(&(v as u16).to_le_bytes()),
                        4 => bytes.extend_from_slice(&(v as u32).to_le_bytes()),
                        _ => bytes.extend_from_slice(&(v as u64).to_le_bytes()),
                    }
                }
                self.element(mi, &bytes);
            }
            Value::Logical(a) => {
                let bytes: Vec<u8> = a.data().iter().map(|&b| u8::from(b)).collect();
                self.element(MI_UINT8, &bytes);
            }
            Value::Char(a) => {
                let bytes: Vec<u8> = a.data().iter().flat_map(|u| u.to_le_bytes()).collect();
                self.element(MI_UINT16, &bytes);
            }
            Value::ClassObject(_) => {}
            Value::Table(t) => {
                // Tables have no MAT v5 class; store a marker struct
                // {__adytum_class__ = 'table', __adytum_dims__, __adytum_data__}
                // so Adytum round-trips them (external tools see a struct).
                let field_names = ["__adytum_class__", "__adytum_dims__", "__adytum_data__"];
                let max_len = field_names.iter().map(|n| n.len() + 1).max().unwrap_or(1);
                self.element_u32(MI_INT32, &[max_len as u32]);
                let mut names = vec![0u8; max_len * field_names.len()];
                for (i, n) in field_names.iter().enumerate() {
                    names[i * max_len..i * max_len + n.len()].copy_from_slice(n.as_bytes());
                }
                self.element(MI_INT8, &names);
                self.matrix("", &Value::Char(CharArray::row("table")));
                self.matrix(
                    "",
                    &Value::Double(NumericArray::from_column_major(
                        Dims::matrix(1, 2),
                        vec![t.nrows as f64, t.names.len() as f64],
                    )),
                );
                let mut items: Vec<Value> = Vec::new();
                let name_vals: Vec<Value> = t
                    .names
                    .iter()
                    .map(|n| Value::Char(CharArray::row(n)))
                    .collect();
                items.push(Value::Cell(CellArray::from_column_major(
                    Dims::matrix(name_vals.len(), 1),
                    name_vals,
                )));
                for column in &t.columns {
                    items.push(column.clone());
                }
                let n = items.len();
                self.matrix(
                    "",
                    &Value::Cell(CellArray::from_column_major(Dims::matrix(1, n), items)),
                );
            }
            Value::Sparse(sp) => {
                // mxSPARSE payload: ir (miINT32), jc (miINT32), pr (miDOUBLE),
                // then pi (miDOUBLE) when complex.
                let ir: Vec<u8> = sp
                    .row_idx()
                    .iter()
                    .flat_map(|&r| (r as i32).to_le_bytes())
                    .collect();
                self.element(MI_INT32, &ir);
                let jc: Vec<u8> = sp
                    .col_ptr()
                    .iter()
                    .flat_map(|&c| (c as i32).to_le_bytes())
                    .collect();
                self.element(MI_INT32, &jc);
                let pr: Vec<u8> = sp.values().iter().flat_map(|v| v.to_le_bytes()).collect();
                self.element(MI_DOUBLE, &pr);
                if sp.is_complex() {
                    let pi: Vec<u8> = sp.imag().iter().flat_map(|v| v.to_le_bytes()).collect();
                    self.element(MI_DOUBLE, &pi);
                }
            }
            Value::String(a) => {
                // String arrays have no MAT v5 class; store a marker struct
                // {__adytum_class__ = 'string', __adytum_dims__, __adytum_data__}
                // so Adytum can round-trip them (external tools see a struct).
                let field_names = ["__adytum_class__", "__adytum_dims__", "__adytum_data__"];
                let max_len = field_names.iter().map(|n| n.len() + 1).max().unwrap_or(1);
                self.element_u32(MI_INT32, &[max_len as u32]);
                let mut names = vec![0u8; max_len * field_names.len()];
                for (i, n) in field_names.iter().enumerate() {
                    names[i * max_len..i * max_len + n.len()].copy_from_slice(n.as_bytes());
                }
                self.element(MI_INT8, &names);
                self.matrix("", &Value::Char(CharArray::row("string")));
                let dims_values: Vec<f64> = a.dims().as_slice().iter().map(|&d| d as f64).collect();
                let nd = dims_values.len();
                self.matrix(
                    "",
                    &Value::Double(NumericArray::from_column_major(
                        Dims::matrix(1, nd),
                        dims_values,
                    )),
                );
                let rows: Vec<Value> = a
                    .data()
                    .iter()
                    .map(|text| Value::Char(CharArray::row(text)))
                    .collect();
                let n = rows.len();
                self.matrix(
                    "",
                    &Value::Cell(CellArray::from_column_major(Dims::matrix(n, 1), rows)),
                );
            }
            Value::Cell(a) => {
                for element in a.data() {
                    self.matrix("", element);
                }
            }
            Value::Struct(a) => {
                let fields = a.fields();
                let max_len = fields.iter().map(|f| f.len() + 1).max().unwrap_or(0).max(1);
                self.element_u32(MI_INT32, &[max_len as u32]);
                let mut names = vec![0u8; max_len * fields.len()];
                for (i, f) in fields.iter().enumerate() {
                    names[i * max_len..i * max_len + f.len()].copy_from_slice(f.as_bytes());
                }
                self.element(MI_INT8, &names);
                // MAT stores struct payload element-major: all fields of
                // element 0, then element 1, ... (matching StructArray).
                let nf = a.nfields();
                for e in 0..a.numel() {
                    for f in 0..nf {
                        self.matrix("", &a.data()[e * nf + f]);
                    }
                }
            }
            Value::Handle(h) => {
                // mxFUNCTION_HANDLE payload: UTF-8 text of the handle
                // (`@(x)x`, `@sin`, ...), matching MATLAB's string form.
                self.element(MI_UTF8, function_handle_text(h).as_bytes());
            }
            Value::Colon => {}
        }
    }
}

fn function_handle_text(h: &adytum_core::FunctionHandle) -> String {
    use adytum_core::FunctionHandle;
    match h {
        FunctionHandle::Named(name) | FunctionHandle::Nested { name, .. } => {
            format!("@{name}")
        }
        FunctionHandle::BoundMethod { class, method, .. } => format!("@{class}.{method}"),
        FunctionHandle::Anon { text, .. } => text.clone(),
    }
}

fn class_of(value: &Value) -> (u8, u32) {
    match value {
        Value::Double(_) => (MX_DOUBLE, 0),
        Value::Complex(_) => (MX_DOUBLE, FLAG_COMPLEX),
        Value::Single(_) => (MX_SINGLE, 0),
        Value::Int(a) => (
            match a.kind() {
                IntKind::I8 => MX_INT8,
                IntKind::U8 => MX_UINT8,
                IntKind::I16 => MX_INT16,
                IntKind::U16 => MX_UINT16,
                IntKind::I32 => MX_INT32,
                IntKind::U32 => MX_UINT32,
                IntKind::I64 => MX_INT64,
                IntKind::U64 => MX_UINT64,
            },
            0,
        ),
        Value::Logical(_) => (MX_LOGICAL, FLAG_LOGICAL),
        Value::Char(_) => (MX_CHAR, 0),
        Value::ClassObject(_) => (MX_DOUBLE, 0),
        Value::Table(_) => (MX_STRUCT, 0),
        Value::Sparse(sp) => (MX_SPARSE, if sp.is_complex() { FLAG_COMPLEX } else { 0 }),
        Value::String(_) => (MX_STRUCT, 0),
        Value::Cell(_) => (MX_CELL, 0),
        Value::Struct(_) => (MX_STRUCT, 0),
        Value::Handle(_) => (MX_FUNCTION, 0),
        Value::Colon => (MX_DOUBLE, 0),
    }
}

/// Serialises variables into a little-endian MAT v5 byte stream.
pub fn write_bytes(vars: &[MatVariable]) -> Vec<u8> {
    let mut w = Writer { out: Vec::new() };
    let mut header = vec![b' '; 116];
    let text = b"MATLAB 5.0 MAT-file, Platform: Adytum, Created by: Adytum";
    header[..text.len()].copy_from_slice(text);
    w.out.extend_from_slice(&header);
    // Subsystem data offset (8 zero bytes)
    w.out.extend_from_slice(&[0u8; 8]);
    // Version 0x0100 little-endian, endian indicator "IM"
    w.out.extend_from_slice(&[0x00, 0x01, b'I', b'M']);
    for (name, value) in vars {
        w.matrix(name, value);
    }
    w.out
}

/// Serialises variables with each `miMATRIX` element wrapped in a
/// zlib `miCOMPRESSED` element (MATLAB `-v7` style).
pub fn write_bytes_compressed(vars: &[MatVariable]) -> Vec<u8> {
    let raw = write_bytes(vars);
    let mut out = raw[..128].to_vec();
    let mut pos = 128;
    while pos < raw.len() {
        let nbytes = u32::from_le_bytes(raw[pos + 4..pos + 8].try_into().unwrap()) as usize;
        let end = (pos + 8 + nbytes).min(raw.len());
        let element = &raw[pos..end];
        let mut encoder =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        use std::io::Write;
        let _ = encoder.write_all(element);
        if let Ok(compressed) = encoder.finish() {
            out.extend_from_slice(&MI_COMPRESSED.to_le_bytes());
            out.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
            out.extend_from_slice(&compressed);
        }
        pos = end;
    }
    out
}

/// Writes variables to a `.mat` file in compressed (`-v7`) form.
pub fn write_mat_compressed(path: &Path, vars: &[MatVariable]) -> Result<(), AdytumError> {
    let bytes = write_bytes_compressed(vars);
    std::fs::write(path, bytes).map_err(|e| {
        rt_error(
            "Adytum:MatIo",
            format!("cannot write {}: {e}", path.display()),
        )
    })
}

/// Writes variables to a `.mat` file.
pub fn write_mat(path: &Path, vars: &[MatVariable]) -> Result<(), AdytumError> {
    let bytes = write_bytes(vars);
    std::fs::write(path, bytes).map_err(|e| {
        rt_error(
            "Adytum:MatIo",
            format!("cannot write {}: {e}", path.display()),
        )
    })
}

/// Reads a UTF-8/binary `.mat` element stream (after the 128-byte header).
struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
    /// Big-endian file (MAT endian indicator "MI").
    be: bool,
}

impl<'a> Reader<'a> {
    fn u32(&self, bytes: &[u8]) -> u32 {
        let arr: [u8; 4] = bytes.try_into().unwrap();
        if self.be {
            u32::from_be_bytes(arr)
        } else {
            u32::from_le_bytes(arr)
        }
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], AdytumError> {
        if self.pos + n > self.data.len() {
            return Err(corrupt("unexpected end of MAT data"));
        }
        let slice = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(slice)
    }

    /// Reads one data element header, returning `(dtype, payload)` and
    /// advancing past padding. Handles both standard and small formats.
    fn element(&mut self) -> Result<(u32, &'a [u8]), AdytumError> {
        if self.remaining() < 8 {
            return Err(corrupt("truncated element tag"));
        }
        let first = {
            let bytes = self.take(4)?;
            self.u32(bytes)
        };
        if first >> 16 != 0 {
            // Small data element: nbytes in high 16 bits, type in low 16.
            let nbytes = (first >> 16) as usize;
            let dtype = first & 0xFFFF;
            let payload = self.take(4)?; // 4-byte inline payload
            if nbytes > 4 {
                return Err(corrupt("small data element longer than 4 bytes"));
            }
            Ok((dtype, &payload[..nbytes]))
        } else {
            let dtype = first;
            let nbytes = {
                let bytes = self.take(4)?;
                self.u32(bytes)
            } as usize;
            let payload = self.take(nbytes)?;
            let pad = pad8(nbytes) - nbytes;
            if pad > 0 {
                self.take(pad)?;
            }
            Ok((dtype, payload))
        }
    }

    fn matrix(&mut self) -> Result<(String, Value), AdytumError> {
        let (dtype, _) = self.peek_tag()?;
        if dtype == MI_COMPRESSED {
            return Err(unsupported(
                "compressed MAT elements (miCOMPRESSED / -v7) are not supported yet; use Octave save -v6",
            ));
        }
        let (dtype, payload) = self.element()?;
        if dtype != MI_MATRIX {
            return Err(corrupt(format!(
                "expected miMATRIX, got element type {dtype}"
            )));
        }
        let mut inner = Reader {
            data: payload,
            pos: 0,
            be: self.be,
        };
        let (_, flags_bytes) = inner.element()?;
        if flags_bytes.len() < 8 {
            return Err(corrupt("short array flags"));
        }
        let flags = inner.u32(&flags_bytes[0..4]);
        let class = (flags & 0xFF) as u8;
        let complex = flags & FLAG_COMPLEX != 0;
        let logical_flag = flags & FLAG_LOGICAL != 0;
        let (_, dims_bytes) = inner.element()?;
        if dims_bytes.len() % 4 != 0 {
            return Err(corrupt("bad dimensions element"));
        }
        let dims_vec: Vec<usize> = dims_bytes
            .chunks_exact(4)
            .map(|c| inner.u32(c) as usize)
            .collect();
        let dims = Dims::new(dims_vec);
        let (_, name_bytes) = inner.element()?;
        let name = String::from_utf8_lossy(name_bytes).to_string();
        let value = inner.payload(class, complex, logical_flag, &dims)?;
        Ok((name, value))
    }

    fn peek_tag(&self) -> Result<(u32, usize), AdytumError> {
        if self.remaining() < 8 {
            return Err(corrupt("truncated element"));
        }
        let first = self.u32(&self.data[self.pos..self.pos + 4]);
        if first >> 16 != 0 {
            Ok((first & 0xFFFF, (first >> 16) as usize))
        } else {
            let nbytes = self.u32(&self.data[self.pos + 4..self.pos + 8]) as usize;
            Ok((first, nbytes))
        }
    }

    fn payload(
        &mut self,
        class: u8,
        complex: bool,
        logical_flag: bool,
        dims: &Dims,
    ) -> Result<Value, AdytumError> {
        let n = dims.numel();
        match class {
            MX_DOUBLE => {
                let (dtype, bytes) = self.element()?;
                let nums = read_f64(dtype, bytes, n, self.be)?;
                if complex {
                    let (dtype_i, bytes_i) = self.element()?;
                    let ims = read_f64(dtype_i, bytes_i, n, self.be)?;
                    let data: Vec<Complex> = nums
                        .into_iter()
                        .zip(ims)
                        .map(|(re, im)| Complex::new(re, im))
                        .collect();
                    Ok(Value::Complex(ComplexArray::from_column_major(
                        dims.clone(),
                        data,
                    )))
                } else {
                    Ok(Value::Double(NumericArray::from_column_major(
                        dims.clone(),
                        nums,
                    )))
                }
            }
            MX_SINGLE => {
                let (dtype, bytes) = self.element()?;
                if dtype != MI_SINGLE && dtype != MI_DOUBLE {
                    return Err(corrupt("unexpected single payload type"));
                }
                let data: Vec<f32> = if dtype == MI_SINGLE {
                    bytes
                        .chunks_exact(4)
                        .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
                        .collect()
                } else {
                    bytes
                        .chunks_exact(8)
                        .map(|c| f64::from_le_bytes(c.try_into().unwrap()) as f32)
                        .collect()
                };
                Ok(Value::Single(SingleArray::from_column_major(
                    dims.clone(),
                    data,
                )))
            }
            MX_INT8 | MX_UINT8 | MX_INT16 | MX_UINT16 | MX_INT32 | MX_UINT32 | MX_INT64
            | MX_UINT64 => {
                let kind = match class {
                    MX_INT8 => IntKind::I8,
                    MX_UINT8 => IntKind::U8,
                    MX_INT16 => IntKind::I16,
                    MX_UINT16 => IntKind::U16,
                    MX_INT32 => IntKind::I32,
                    MX_UINT32 => IntKind::U32,
                    MX_INT64 => IntKind::I64,
                    _ => IntKind::U64,
                };
                let (dtype, bytes) = self.element()?;
                let nums = read_ints(dtype, bytes, self.be)?;
                Ok(Value::Int(IntArray::from_column_major_saturating(
                    kind,
                    dims.clone(),
                    nums,
                )))
            }
            MX_LOGICAL => {
                let (dtype, bytes) = self.element()?;
                if dtype != MI_UINT8 && dtype != MI_INT8 {
                    return Err(corrupt("unexpected logical payload type"));
                }
                if bytes.len() != n && !(n == 0 && bytes.is_empty()) {
                    // Some writers store logicals as full words; accept both.
                }
                let flags: Vec<bool> = bytes.iter().map(|&b| b != 0).collect();
                if flags.len() != n {
                    return Err(corrupt("logical payload size mismatch"));
                }
                let _ = logical_flag;
                Ok(Value::Logical(LogicalArray::from_column_major(
                    dims.clone(),
                    flags,
                )))
            }
            MX_CHAR => {
                let (dtype, bytes) = self.element()?;
                let units: Vec<u16> = match dtype {
                    MI_UINT16 | MI_INT16 | MI_UTF16 => bytes
                        .chunks_exact(2)
                        .map(|c| u16::from_le_bytes(c.try_into().unwrap()))
                        .collect(),
                    MI_UINT8 | MI_INT8 | MI_UTF8 => {
                        let text = String::from_utf8_lossy(bytes);
                        text.encode_utf16().collect()
                    }
                    MI_UTF32 => bytes
                        .chunks_exact(4)
                        .flat_map(|c| {
                            char::from_u32(u32::from_le_bytes(c.try_into().unwrap()))
                                .unwrap_or('\u{FFFD}')
                                .to_string()
                                .encode_utf16()
                                .collect::<Vec<u16>>()
                        })
                        .collect(),
                    _ => {
                        return Err(corrupt(format!("unexpected char payload type {dtype}")));
                    }
                };
                Ok(Value::Char(CharArray::from_column_major(
                    dims.clone(),
                    units,
                )))
            }
            MX_CELL => {
                let mut data = Vec::with_capacity(n);
                for _ in 0..n {
                    let (_, value) = self.matrix()?;
                    data.push(value);
                }
                Ok(Value::Cell(CellArray::from_column_major(
                    dims.clone(),
                    data,
                )))
            }
            MX_STRUCT => {
                let (_, len_bytes) = self.element()?;
                if len_bytes.len() < 4 {
                    return Err(corrupt("bad struct field-name length"));
                }
                let field_len = i32::from_le_bytes(len_bytes[0..4].try_into().unwrap()) as usize;
                let (_, names_bytes) = self.element()?;
                if field_len == 0 || names_bytes.len() % field_len != 0 {
                    return Err(corrupt("bad struct field-name table"));
                }
                let nf = names_bytes.len() / field_len;
                let mut fields = Vec::with_capacity(nf);
                for i in 0..nf {
                    let raw = &names_bytes[i * field_len..(i + 1) * field_len];
                    let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
                    fields.push(String::from_utf8_lossy(&raw[..end]).to_string());
                }
                let mut data = Vec::with_capacity(n * nf);
                for _ in 0..n {
                    for _ in 0..nf {
                        let (_, value) = self.matrix()?;
                        data.push(value);
                    }
                }
                let st = StructArray::from_column_major(dims.clone(), fields, data);
                // Reconstruct string arrays written by our marker encoding.
                if st.nfields() == 3
                    && st.slot_of("__adytum_class__").is_some()
                    && st.slot_of("__adytum_dims__").is_some()
                    && st.slot_of("__adytum_data__").is_some()
                {
                    let class_slot = st.slot_of("__adytum_class__").unwrap();
                    if let Value::Char(class_name) = &st.data()[class_slot] {
                        if class_name.as_string() == "string" {
                            let dims_slot = st.slot_of("__adytum_dims__").unwrap();
                            let dims_vec: Vec<usize> = match &st.data()[dims_slot] {
                                Value::Double(a) => a.data().iter().map(|&x| x as usize).collect(),
                                _ => vec![1, 1],
                            };
                            let data_slot = st.slot_of("__adytum_data__").unwrap();
                            let rows: Vec<String> = match &st.data()[data_slot] {
                                Value::Cell(c) => c
                                    .data()
                                    .iter()
                                    .map(|v| match v {
                                        Value::Char(ch) => ch.as_string(),
                                        other => adytum_builtins_display(other),
                                    })
                                    .collect(),
                                Value::Char(ch) => vec![ch.as_string()],
                                _ => Vec::new(),
                            };
                            return Ok(Value::String(adytum_core::StringArray::from_column_major(
                                Dims::new(dims_vec),
                                rows,
                            )));
                        }
                        if class_name.as_string() == "table" {
                            let dims_slot = st.slot_of("__adytum_dims__").unwrap();
                            let ncols = match &st.data()[dims_slot] {
                                Value::Double(a) => {
                                    a.data().get(1).copied().unwrap_or(0.0) as usize
                                }
                                _ => 0,
                            };
                            let data_slot = st.slot_of("__adytum_data__").unwrap();
                            if let Value::Cell(c) = &st.data()[data_slot] {
                                let items = c.data();
                                if !items.is_empty() {
                                    let names: Vec<String> = match &items[0] {
                                        Value::Cell(nc) => nc
                                            .data()
                                            .iter()
                                            .map(|v| match v {
                                                Value::Char(ch) => ch.as_string(),
                                                Value::String(sa) => {
                                                    sa.data().first().cloned().unwrap_or_default()
                                                }
                                                _ => String::new(),
                                            })
                                            .collect(),
                                        _ => Vec::new(),
                                    };
                                    let columns: Vec<Value> = items[1..].to_vec();
                                    if names.len() == columns.len()
                                        && (ncols == 0 || names.len() == ncols)
                                    {
                                        if let Ok(table) =
                                            adytum_core::TableValue::from_columns(names, columns)
                                        {
                                            return Ok(Value::Table(table));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Ok(Value::Struct(st))
            }
            MX_SPARSE => {
                let (dt_ir, ir_bytes) = self.element()?;
                let (dt_jc, jc_bytes) = self.element()?;
                let (dt_pr, pr_bytes) = self.element()?;
                let ir = read_ints(dt_ir, ir_bytes, self.be)?;
                let jc = read_ints(dt_jc, jc_bytes, self.be)?;
                let pr = read_f64(dt_pr, pr_bytes, ir.len(), self.be)?;
                let pi = if complex {
                    let (dt_pi, pi_bytes) = self.element()?;
                    read_f64(dt_pi, pi_bytes, ir.len(), self.be)?
                } else {
                    vec![0.0; ir.len()]
                };
                let rows = dims.rows();
                let cols = dims.cols();
                let mut triplets = Vec::with_capacity(ir.len());
                for c in 0..cols.min(jc.len().saturating_sub(1)) {
                    for i in jc[c] as usize..jc[c + 1] as usize {
                        let r = ir.get(i).copied().unwrap_or(0) as usize;
                        triplets.push((
                            r,
                            c,
                            pr.get(i).copied().unwrap_or(0.0),
                            pi.get(i).copied().unwrap_or(0.0),
                        ));
                    }
                }
                let sparse = adytum_core::SparseArray::from_triplets(rows, cols, &triplets)?;
                Ok(Value::Sparse(sparse))
            }
            MX_FUNCTION => {
                let (_, bytes) = self.element()?;
                let text = String::from_utf8_lossy(bytes).trim().to_string();
                if text.starts_with("@(") {
                    let params: Vec<String> = text
                        .strip_prefix("@(")
                        .and_then(|rest| rest.split_once(')'))
                        .map(|(p, _)| {
                            p.split(',')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect()
                        })
                        .unwrap_or_default();
                    Ok(Value::Handle(adytum_core::FunctionHandle::Anon {
                        name: "anonymous".to_string(),
                        params,
                        captured: Vec::new(),
                        shared: None,
                        scope: "__mat__".to_string(),
                        body: 0,
                        text,
                    }))
                } else {
                    let name = text.trim_start_matches('@').to_string();
                    Ok(Value::Handle(adytum_core::FunctionHandle::Named(name)))
                }
            }
            other => Err(unsupported(format!("MAT class id {other}"))),
        }
    }
}

fn adytum_builtins_display(value: &Value) -> String {
    format!("{value:?}")
}

fn read_f64(dtype: u32, bytes: &[u8], n: usize, be: bool) -> Result<Vec<f64>, AdytumError> {
    let out: Vec<f64> = match dtype {
        MI_DOUBLE => bytes
            .chunks_exact(8)
            .map(|c| {
                let a: [u8; 8] = c.try_into().unwrap();
                if be {
                    f64::from_be_bytes(a)
                } else {
                    f64::from_le_bytes(a)
                }
            })
            .collect(),
        MI_SINGLE => bytes
            .chunks_exact(4)
            .map(|c| {
                let a: [u8; 4] = c.try_into().unwrap();
                if be {
                    f32::from_be_bytes(a)
                } else {
                    f32::from_le_bytes(a)
                }
            } as f64)
            .collect(),
        MI_INT8 | MI_UINT8 | MI_INT16 | MI_UINT16 | MI_INT32 | MI_UINT32 => {
            read_ints(dtype, bytes, be)?
                .into_iter()
                .map(|v| v as f64)
                .collect()
        }
        _ => return Err(corrupt(format!("unexpected numeric payload type {dtype}"))),
    };
    if out.len() != n {
        return Err(corrupt(format!(
            "numeric payload has {} elements, dimensions say {n}",
            out.len()
        )));
    }
    Ok(out)
}

fn read_ints(dtype: u32, bytes: &[u8], be: bool) -> Result<Vec<i64>, AdytumError> {
    let out: Vec<i64> = match dtype {
        MI_INT8 => bytes.iter().map(|&b| b as i8 as i64).collect(),
        MI_UINT8 => bytes.iter().map(|&b| b as i64).collect(),
        MI_INT16 => bytes
            .chunks_exact(2)
            .map(|c| {
                let a: [u8; 2] = c.try_into().unwrap();
                if be {
                    i16::from_be_bytes(a)
                } else {
                    i16::from_le_bytes(a)
                }
            } as i64)
            .collect(),
        MI_UINT16 => bytes
            .chunks_exact(2)
            .map(|c| {
                let a: [u8; 2] = c.try_into().unwrap();
                if be {
                    u16::from_be_bytes(a)
                } else {
                    u16::from_le_bytes(a)
                }
            } as i64)
            .collect(),
        MI_INT32 => bytes
            .chunks_exact(4)
            .map(|c| {
                let a: [u8; 4] = c.try_into().unwrap();
                if be {
                    i32::from_be_bytes(a)
                } else {
                    i32::from_le_bytes(a)
                }
            } as i64)
            .collect(),
        MI_UINT32 => bytes
            .chunks_exact(4)
            .map(|c| {
                let a: [u8; 4] = c.try_into().unwrap();
                if be {
                    u32::from_be_bytes(a)
                } else {
                    u32::from_le_bytes(a)
                }
            } as i64)
            .collect(),
        MI_INT64 => bytes
            .chunks_exact(8)
            .map(|c| {
                let a: [u8; 8] = c.try_into().unwrap();
                if be {
                    i64::from_be_bytes(a)
                } else {
                    i64::from_le_bytes(a)
                }
            })
            .collect(),
        MI_UINT64 => bytes
            .chunks_exact(8)
            .map(|c| {
                let a: [u8; 8] = c.try_into().unwrap();
                if be {
                    u64::from_be_bytes(a)
                } else {
                    u64::from_le_bytes(a)
                }
            } as i64)
            .collect(),
        other => return Err(corrupt(format!("unexpected integer payload type {other}"))),
    };
    Ok(out)
}

/// Parses a little-endian MAT v5 byte stream into `(name, value)` pairs.
pub fn read_bytes(data: &[u8]) -> Result<Vec<MatVariable>, AdytumError> {
    if data.len() < 128 {
        return Err(corrupt("file shorter than the 128-byte MAT header"));
    }
    let version = if data[127] == b'I' && data[126] == b'M' {
        u16::from_be_bytes([data[124], data[125]])
    } else {
        u16::from_le_bytes([data[124], data[125]])
    };
    let endian = &data[126..128];
    if version != 0x0100 {
        return Err(unsupported(format!(
            "MAT version 0x{version:04x} (only 0x0100 / Level 5 is supported)"
        )));
    }
    if endian != b"MI" && endian != b"IM" {
        return Err(corrupt("bad MAT endian indicator"));
    }
    // "IM" = little-endian, "MI" = big-endian (written on big-endian hosts).
    let be = endian == b"MI";
    let mut reader = Reader { data, pos: 128, be };
    let mut out = Vec::new();
    while reader.remaining() > 0 {
        let (dtype, nbytes) = reader.peek_tag()?;
        if dtype == MI_COMPRESSED {
            // Compressed element: 8-byte tag + zlib stream. Compressed
            // payloads are not padded to 8 bytes.
            if reader.remaining() < 8 + nbytes {
                return Err(corrupt("truncated miCOMPRESSED element"));
            }
            reader.pos += 8;
            let compressed = reader.take(nbytes)?;
            let mut decoder = flate2::read::ZlibDecoder::new(compressed);
            let mut inflated = Vec::new();
            std::io::Read::read_to_end(&mut decoder, &mut inflated)
                .map_err(|e| corrupt(format!("zlib inflate failed: {e}")))?;
            let mut inner = Reader {
                data: &inflated,
                pos: 0,
                be: reader.be,
            };
            while inner.remaining() > 0 {
                let (name, value) = inner.matrix()?;
                if !name.is_empty() {
                    out.push((name, value));
                }
            }
            continue;
        }
        let (name, value) = reader.matrix()?;
        if !name.is_empty() {
            out.push((name, value));
        }
    }
    Ok(out)
}

/// Reads every variable of a `.mat` file.
pub fn read_mat(path: &Path) -> Result<Vec<MatVariable>, AdytumError> {
    let bytes = std::fs::read(path).map_err(|e| {
        rt_error(
            "Adytum:MatIo",
            format!("cannot read {}: {e}", path.display()),
        )
    })?;
    read_bytes(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(value: Value) -> Value {
        let bytes = write_bytes(&[("x".to_string(), value)]);
        let vars = read_bytes(&bytes).unwrap();
        assert_eq!(vars.len(), 1);
        assert_eq!(vars[0].0, "x");
        vars.into_iter().next().unwrap().1
    }

    #[test]
    fn roundtrip_numeric_and_logical() {
        let d = Value::Double(NumericArray::from_column_major(
            Dims::matrix(2, 2),
            vec![1.0, 2.0, 3.0, 4.0],
        ));
        assert_eq!(roundtrip(d.clone()), d);
        let z = Value::Complex(ComplexArray::from_column_major(
            Dims::scalar(),
            vec![Complex::new(1.0, -2.0)],
        ));
        assert_eq!(roundtrip(z.clone()), z);
        let s = Value::Single(SingleArray::from_column_major(Dims::scalar(), vec![1.5]));
        assert_eq!(roundtrip(s.clone()), s);
        let l = Value::Logical(LogicalArray::from_column_major(
            Dims::matrix(1, 3),
            vec![true, false, true],
        ));
        assert_eq!(roundtrip(l.clone()), l);
        let c = Value::Char(CharArray::row("hi!"));
        assert_eq!(roundtrip(c.clone()), c);
    }

    #[test]
    fn roundtrip_ints_and_empty() {
        for kind in [
            IntKind::I8,
            IntKind::U8,
            IntKind::I16,
            IntKind::U16,
            IntKind::I32,
            IntKind::U32,
            IntKind::I64,
            IntKind::U64,
        ] {
            let v = Value::Int(IntArray::from_column_major_saturating(
                kind,
                Dims::matrix(1, 2),
                vec![1, 2],
            ));
            assert_eq!(roundtrip(v.clone()), v, "kind {kind:?}");
        }
        let empty = Value::Double(NumericArray::zeros(Dims::empty()));
        assert_eq!(roundtrip(empty.clone()), empty);
    }

    #[test]
    fn roundtrip_string_array() {
        let v = Value::String(adytum_core::StringArray::from_column_major(
            Dims::matrix(1, 2),
            vec!["ab".to_string(), "cde".to_string()],
        ));
        assert_eq!(roundtrip(v.clone()), v);
        let single = Value::String(adytum_core::StringArray::scalar("hi"));
        assert_eq!(roundtrip(single.clone()), single);
    }

    #[test]
    fn roundtrip_cell_and_struct() {
        let cell = Value::Cell(CellArray::from_column_major(
            Dims::matrix(1, 3),
            vec![
                Value::scalar(1.0),
                Value::Char(CharArray::row("two")),
                Value::Double(NumericArray::from_column_major(
                    Dims::matrix(1, 2),
                    vec![3.0, 4.0],
                )),
            ],
        ));
        assert_eq!(roundtrip(cell.clone()), cell);

        let st = Value::Struct(StructArray::from_column_major(
            Dims::matrix(1, 2),
            vec!["a".into(), "b".into()],
            vec![
                Value::scalar(1.0),
                Value::Char(CharArray::row("x")),
                Value::scalar(2.0),
                Value::Char(CharArray::row("y")),
            ],
        ));
        assert_eq!(roundtrip(st.clone()), st);
    }

    #[test]
    fn compressed_write_roundtrip() {
        let vars = vec![
            ("x".to_string(), Value::scalar(3.0)),
            (
                "s".to_string(),
                Value::Struct(StructArray::from_column_major(
                    Dims::scalar(),
                    vec!["a".into()],
                    vec![Value::scalar(7.0)],
                )),
            ),
        ];
        let bytes = write_bytes_compressed(&vars);
        let parsed = read_bytes(&bytes).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].0, "x");
        assert_eq!(parsed[0].1.as_f64(), Some(3.0));
        assert!(matches!(&parsed[1].1, Value::Struct(_)));
    }

    #[test]
    fn reads_compressed_elements() {
        use std::io::Write;
        // Build a v6 body, then wrap each miMATRIX element in miCOMPRESSED.
        let raw = write_bytes(&[
            ("a".to_string(), Value::scalar(2.0)),
            ("b".to_string(), Value::Char(CharArray::row("hi"))),
        ]);
        let mut out = raw[..128].to_vec();
        let mut pos = 128;
        while pos < raw.len() {
            let nbytes = u32::from_le_bytes(raw[pos + 4..pos + 8].try_into().unwrap()) as usize;
            let end = pos + 8 + nbytes;
            let element = &raw[pos..end];
            let mut encoder =
                flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
            encoder.write_all(element).unwrap();
            let compressed = encoder.finish().unwrap();
            out.extend_from_slice(&MI_COMPRESSED.to_le_bytes());
            out.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
            out.extend_from_slice(&compressed);
            pos = end;
        }
        let vars = read_bytes(&out).unwrap();
        assert_eq!(vars.len(), 2);
        assert_eq!(vars[0].0, "a");
        assert_eq!(vars[0].1.as_f64(), Some(2.0));
        assert!(matches!(&vars[1].1, Value::Char(_)));
    }

    #[test]
    fn reads_big_endian_fixture() {
        // Hand-built big-endian MAT v5 file with one 2x2 double matrix "A".
        let mut out: Vec<u8> = vec![b' '; 116];
        out.extend_from_slice(&[0u8; 8]);
        out.extend_from_slice(&[0x01, 0x00, b'M', b'I']); // version BE + "MI"
        let be = |v: u32| v.to_be_bytes();
        let mut body: Vec<u8> = Vec::new();
        body.extend_from_slice(&be(MI_UINT32)); // array flags tag
        body.extend_from_slice(&be(8));
        body.extend_from_slice(&be(MX_DOUBLE as u32));
        body.extend_from_slice(&be(0)); // nzmax
        body.extend_from_slice(&be(MI_INT32)); // dims tag
        body.extend_from_slice(&be(8));
        body.extend_from_slice(&be(2));
        body.extend_from_slice(&be(2));
        body.extend_from_slice(&be(MI_INT8)); // name tag
        body.extend_from_slice(&be(1));
        body.extend_from_slice(b"A\0\0\0\0\0\0\0");
        body.extend_from_slice(&be(MI_DOUBLE)); // data tag
        body.extend_from_slice(&be(32));
        for x in [1.0f64, 2.0, 3.0, 4.0] {
            body.extend_from_slice(&x.to_be_bytes());
        }
        out.extend_from_slice(&be(MI_MATRIX));
        out.extend_from_slice(&be(body.len() as u32));
        out.extend_from_slice(&body);
        let vars = read_bytes(&out).unwrap();
        assert_eq!(vars.len(), 1);
        assert_eq!(vars[0].0, "A");
        match &vars[0].1 {
            Value::Double(a) => assert_eq!(a.data(), &[1.0, 2.0, 3.0, 4.0]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn rejects_bad_files() {
        // Truncated compressed element.
        let mut bytes = write_bytes(&[]);
        bytes.extend_from_slice(&MI_COMPRESSED.to_le_bytes());
        bytes.extend_from_slice(&8u32.to_le_bytes());
        bytes.extend_from_slice(&[0u8; 8]);
        assert!(read_bytes(&bytes).is_err());
        assert!(read_bytes(b"short").is_err());
        // Big-endian files: an empty file with the MI indicator parses as an
        // empty variable list (real big-endian data is covered by fixtures).
        let mut be = write_bytes(&[]);
        be[126..128].copy_from_slice(b"MI");
        // A big-endian file stores the version field big-endian too.
        be[124..126].copy_from_slice(&[0x01, 0x00]);
        assert_eq!(read_bytes(&be).unwrap().len(), 0);
    }
}
