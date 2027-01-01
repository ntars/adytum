//! Minimal `.xlsx` spreadsheet support: write a numeric matrix to a single
//! sheet and read the first sheet's numeric cells back.
//!
//! The format is the OPC zip container with a small SpreadsheetML workbook
//! (inline numbers, one worksheet). Legacy binary `.xls` is not read.

use std::io::{Read, Write};
use std::path::Path;

use adytum_core::{AdytumError, Dims, NumericArray, Value, rt_error};

type R = Result<Value, AdytumError>;

fn err(msg: impl Into<String>) -> AdytumError {
    rt_error("Adytum:Xlsx", msg)
}

const CONTENT_TYPES: &str = "[Content_Types].xml";
const RELS: &str = "_rels/.rels";
const WORKBOOK: &str = "xl/workbook.xml";
const WORKBOOK_RELS: &str = "xl/_rels/workbook.xml.rels";
const SHEET1: &str = "xl/worksheets/sheet1.xml";

/// Column letters for a 1-based column index (`1 -> A`, `27 -> AA`).
fn col_letters(mut col: usize) -> String {
    let mut out = Vec::new();
    while col > 0 {
        let rem = (col - 1) % 26;
        out.push((b'A' + rem as u8) as char);
        col = (col - 1) / 26;
    }
    out.reverse();
    out.into_iter().collect()
}

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn cell_text(value: &Value) -> Option<String> {
    match value {
        Value::Char(a) => Some(a.as_string()),
        Value::String(a) => Some(a.data().first().cloned().unwrap_or_default()),
        _ => None,
    }
}

fn cell_number(value: &Value) -> Option<f64> {
    match value {
        Value::Double(a) => a.data().first().copied(),
        Value::Single(a) => a.data().first().map(|&x| x as f64),
        Value::Int(a) => a.data().first().map(|&x| x as f64),
        Value::Logical(a) => a.data().first().map(|&b| if b { 1.0 } else { 0.0 }),
        _ => None,
    }
}

/// Writes a numeric matrix (or mixed cell array) to `path` as a single-sheet
/// `.xlsx` file.
pub fn write_xlsx(path: &Path, matrix: &Value) -> Result<(), AdytumError> {
    let is_cell = matches!(matrix, Value::Cell(_));
    let (dims, data): (Dims, Vec<f64>) = match matrix {
        Value::Double(a) => (a.dims().clone(), a.data().to_vec()),
        Value::Single(a) => (
            a.dims().clone(),
            a.data().iter().map(|&x| x as f64).collect(),
        ),
        Value::Int(a) => (
            a.dims().clone(),
            a.data().iter().map(|&x| x as f64).collect(),
        ),
        Value::Logical(a) => (
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&b| if b { 1.0 } else { 0.0 })
                .collect(),
        ),
        Value::Cell(c) => (c.dims().clone(), vec![0.0; c.numel()]),
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "writematrix: expected a numeric matrix",
            ));
        }
    };
    let (rows, cols) = (dims.rows(), dims.cols());

    let mut sheet = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>",
    );
    for r in 0..rows {
        sheet.push_str(&format!("<row r=\"{}\">", r + 1));
        for c in 0..cols {
            let cell = format!("{}{}", col_letters(c + 1), r + 1);
            if is_cell {
                if let Value::Cell(ca) = matrix {
                    let elem = &ca.data()[r + c * rows];
                    if let Some(text) = cell_text(elem) {
                        sheet.push_str(&format!(
                            "<c r=\"{cell}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
                            escape_xml(&text)
                        ));
                    } else if let Some(v) = cell_number(elem) {
                        if v.is_finite() && v.fract() == 0.0 && v.abs() < 9.0e15 {
                            sheet.push_str(&format!("<c r=\"{cell}\"><v>{}</v></c>", v as i64));
                        } else if v.is_finite() {
                            sheet.push_str(&format!("<c r=\"{cell}\"><v>{v}</v></c>"));
                        } else {
                            sheet.push_str(&format!("<c r=\"{cell}\"/>"));
                        }
                    } else {
                        sheet.push_str(&format!("<c r=\"{cell}\"/>"));
                    }
                }
                continue;
            }
            let v = data[c * rows + r];
            if v.is_finite() && v.fract() == 0.0 && v.abs() < 9.0e15 {
                sheet.push_str(&format!("<c r=\"{cell}\"><v>{}</v></c>", v as i64));
            } else if v.is_finite() {
                sheet.push_str(&format!("<c r=\"{cell}\"><v>{v}</v></c>"));
            } else {
                sheet.push_str(&format!("<c r=\"{cell}\"/>"));
            }
        }
        sheet.push_str("</row>");
    }
    sheet.push_str("</sheetData></worksheet>");

    let content_types = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
<Default Extension=\"xml\" ContentType=\"application/xml\"/>\
<Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\
<Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>\
</Types>";
    let rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>\
</Relationships>";
    let workbook = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
<sheets><sheet name=\"Sheet1\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>";
    let workbook_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/>\
</Relationships>";

    let file = std::fs::File::create(path)
        .map_err(|e| err(format!("cannot create {}: {e}", path.display())))?;
    let mut archive = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, body) in [
        (CONTENT_TYPES, content_types.to_string()),
        (RELS, rels.to_string()),
        (WORKBOOK, workbook.to_string()),
        (WORKBOOK_RELS, workbook_rels.to_string()),
        (SHEET1, sheet),
    ] {
        archive
            .start_file(name, opts)
            .map_err(|e| err(format!("zip: {e}")))?;
        archive
            .write_all(body.as_bytes())
            .map_err(|e| err(format!("zip write: {e}")))?;
    }
    archive
        .finish()
        .map_err(|e| err(format!("zip finish: {e}")))?;
    Ok(())
}

/// Parses the `r="B3"` attribute of a cell into 1-based (row, col).
fn parse_ref(reference: &str) -> Option<(usize, usize)> {
    let mut col = 0usize;
    let mut row = 0usize;
    let mut in_row = false;
    for ch in reference.chars() {
        if ch.is_ascii_alphabetic() {
            col = col * 26 + (ch.to_ascii_uppercase() as usize - 'A' as usize + 1);
        } else if ch.is_ascii_digit() {
            in_row = true;
            row = row * 10 + (ch as usize - '0' as usize);
        }
    }
    if col == 0 || !in_row || row == 0 {
        None
    } else {
        Some((row, col))
    }
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!("{name}=\"");
    let start = tag.find(&key)? + key.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn unescape_xml(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Reads the numeric cells of the first worksheet of an `.xlsx` file.
///
/// Returns a `double` matrix sized to the largest observed row and column;
/// missing cells are `NaN` (empty cells stay NaN).
pub fn read_xlsx(path: &Path) -> Result<Value, AdytumError> {
    let file = std::fs::File::open(path)
        .map_err(|e| err(format!("cannot open {}: {e}", path.display())))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| err(format!("invalid xlsx zip: {e}")))?;
    // Find the first worksheet part (usually xl/worksheets/sheet1.xml).
    let mut sheet_name: Option<String> = None;
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i) {
            if let Ok(name) = entry.name() {
                let name = name.to_string();
                if name.starts_with("xl/worksheets/") && name.ends_with(".xml") {
                    sheet_name = Some(name);
                    break;
                }
            }
        }
    }
    let sheet_name = sheet_name.ok_or_else(|| err("xlsx: no worksheet part found"))?;
    let mut sheet = String::new();
    {
        let mut entry = archive
            .by_name(&sheet_name)
            .map_err(|e| err(format!("cannot open {sheet_name}: {e}")))?;
        entry
            .read_to_string(&mut sheet)
            .map_err(|e| err(format!("cannot read {sheet_name}: {e}")))?;
    }
    parse_sheet(&sheet)
}

fn parse_sheet(sheet: &str) -> Result<Value, AdytumError> {
    enum CellVal {
        Num(f64),
        Text(String),
    }
    let mut cells: Vec<((usize, usize), CellVal)> = Vec::new();
    let mut max_row = 0usize;
    let mut max_col = 0usize;
    let mut any_text = false;
    let mut pos = 0usize;
    while let Some(off) = sheet[pos..].find("<c ") {
        let start = pos + off;
        let Some(rel_gt) = sheet[start..].find('>') else {
            break;
        };
        let gt = start + rel_gt;
        let tag = &sheet[start..gt];
        let Some(reference) = attr(tag, "r") else {
            pos = gt + 1;
            continue;
        };
        let Some((row, col)) = parse_ref(reference) else {
            pos = gt + 1;
            continue;
        };
        let self_closing = tag.ends_with('/');
        let (end, body) = if self_closing {
            (gt + 1, "")
        } else if let Some(ce) = sheet[gt..].find("</c>").map(|i| gt + i) {
            (ce + 4, &sheet[gt + 1..ce])
        } else {
            (gt + 1, "")
        };
        let mut value = CellVal::Num(f64::NAN);
        if let Some(ts) = body.find("<t") {
            if let Some(tgt_rel) = body[ts..].find('>') {
                let tstart = ts + tgt_rel + 1;
                if let Some(te) = body[tstart..].find("</t>") {
                    let text = unescape_xml(&body[tstart..tstart + te]);
                    value = CellVal::Text(text);
                    any_text = true;
                }
            }
        } else if let Some(vs) = body.find("<v>") {
            let vs = vs + 3;
            if let Some(ve) = body[vs..].find("</v>") {
                let text = unescape_xml(&body[vs..vs + ve]);
                if let Ok(parsed) = text.trim().parse::<f64>() {
                    value = CellVal::Num(parsed);
                }
            }
        }
        max_row = max_row.max(row);
        max_col = max_col.max(col);
        cells.push(((row, col), value));
        pos = end.max(gt + 1);
    }
    if max_row == 0 || max_col == 0 {
        return Ok(Value::empty_double());
    }
    if any_text {
        let mut data = vec![Value::scalar(f64::NAN); max_row * max_col];
        for ((row, col), value) in cells {
            data[(col - 1) * max_row + (row - 1)] = match value {
                CellVal::Num(x) => Value::scalar(x),
                CellVal::Text(t) => Value::Char(adytum_core::CharArray::row(&t)),
            };
        }
        return Ok(Value::Cell(adytum_core::CellArray::from_column_major(
            Dims::matrix(max_row, max_col),
            data,
        )));
    }
    let mut data = vec![f64::NAN; max_row * max_col];
    for ((row, col), value) in cells {
        if let CellVal::Num(x) = value {
            data[(col - 1) * max_row + (row - 1)] = x;
        }
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::matrix(max_row, max_col),
        data,
    )))
}

/// Builtin `xlsxwrite(path, matrix)`.
pub fn xlsx_write_builtin(args: &[Value]) -> R {
    let path = match args.first() {
        Some(Value::Char(a)) => a.as_string(),
        Some(Value::String(a)) => a.data().first().cloned().unwrap_or_default(),
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "xlsxwrite: expected a file path string",
            ));
        }
    };
    if path.to_ascii_lowercase().ends_with(".xls") {
        return Err(rt_error(
            "Adytum:Xlsx",
            "xlsxwrite: legacy .xls format is not supported; use .xlsx",
        ));
    }
    let matrix = args.get(1).ok_or_else(|| {
        rt_error(
            "Adytum:InvalidCall",
            "xlsxwrite: expected a matrix as the second argument",
        )
    })?;
    write_xlsx(Path::new(&path), matrix)?;
    Ok(Value::empty_double())
}

/// Builtin `xlsxread(path)`.
pub fn xlsx_read_builtin(args: &[Value]) -> R {
    let path = match args.first() {
        Some(Value::Char(a)) => a.as_string(),
        Some(Value::String(a)) => a.data().first().cloned().unwrap_or_default(),
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "xlsxread: expected a file path string",
            ));
        }
    };
    if path.to_ascii_lowercase().ends_with(".xls") {
        return Err(rt_error(
            "Adytum:Xlsx",
            "xlsxread: legacy .xls format is not supported",
        ));
    }
    read_xlsx(Path::new(&path))
}

/// Sheet names from `xl/workbook.xml` (`<sheet name="...">` attributes).
pub fn read_sheet_names(path: &Path) -> Result<Vec<String>, AdytumError> {
    let file = std::fs::File::open(path)
        .map_err(|e| err(format!("cannot open {}: {e}", path.display())))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| err(format!("invalid xlsx zip: {e}")))?;
    let mut wb = String::new();
    {
        let mut entry = archive
            .by_name(WORKBOOK)
            .map_err(|e| err(format!("cannot open {WORKBOOK}: {e}")))?;
        entry
            .read_to_string(&mut wb)
            .map_err(|e| err(format!("cannot read {WORKBOOK}: {e}")))?;
    }
    let mut names = Vec::new();
    let mut pos = 0usize;
    while let Some(off) = wb[pos..].find("<sheet ") {
        let start = pos + off;
        let Some(rel_gt) = wb[start..].find('>') else {
            break;
        };
        let tag = &wb[start..start + rel_gt];
        if let Some(name) = attr(tag, "name") {
            names.push(unescape_xml(name));
        }
        pos = start + rel_gt + 1;
    }
    if names.is_empty() {
        // Fallback: worksheet parts present in the archive.
        for i in 0..archive.len() {
            if let Ok(entry) = archive.by_index(i) {
                if let Ok(name) = entry.name() {
                    if let Some(rest) = name.strip_prefix("xl/worksheets/") {
                        if let Some(stem) = rest.strip_suffix(".xml") {
                            names.push(stem.to_string());
                        }
                    }
                }
            }
        }
    }
    Ok(names)
}

/// Builtin `sheetnames(path)` -> cell array of sheet name strings.
pub fn sheetnames_builtin(args: &[Value]) -> R {
    let path = match args.first() {
        Some(Value::Char(a)) => a.as_string(),
        Some(Value::String(t)) => t.data().first().cloned().unwrap_or_default(),
        _ => return Err(err("sheetnames: expected a file name")),
    };
    let names = read_sheet_names(Path::new(&path))?;
    let n = names.len();
    let data: Vec<Value> = names
        .into_iter()
        .map(|n| Value::Char(adytum_core::CharArray::row(&n)))
        .collect();
    Ok(Value::Cell(adytum_core::CellArray::from_column_major(
        Dims::matrix(1, n),
        data,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn col_letters_and_refs() {
        assert_eq!(col_letters(1), "A");
        assert_eq!(col_letters(26), "Z");
        assert_eq!(col_letters(27), "AA");
        assert_eq!(parse_ref("B3"), Some((3, 2)));
        assert_eq!(parse_ref("AA10"), Some((10, 27)));
    }

    #[test]
    fn write_and_read_roundtrip() {
        let tmp = std::env::temp_dir().join("adytum_xlsx_test.xlsx");
        let m = Value::Double(NumericArray::from_column_major(
            Dims::matrix(2, 3),
            vec![1.0, 4.0, 2.0, 5.0, 3.0, 6.0],
        ));
        write_xlsx(&tmp, &m).unwrap();
        let back = read_xlsx(&tmp).unwrap();
        match back {
            Value::Double(a) => {
                assert_eq!(a.dims(), &Dims::matrix(2, 3));
                assert_eq!(a.data(), &[1.0, 4.0, 2.0, 5.0, 3.0, 6.0]);
            }
            other => panic!("unexpected {other:?}"),
        }
        let _ = std::fs::remove_file(&tmp);
    }
}
