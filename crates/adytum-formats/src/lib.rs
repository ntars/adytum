//! Self-authored file-format inspection (A-72): recognises and extracts
//! structural metadata from Simulink `.slx` models, Live Script `.mlx`
//! containers, MATLAB `.fig` figure files, `.p` p-code containers and MAT
//! containers, without depending on any external tool.
//!
//! All parsing here is implemented from the documented container shapes
//! (ZIP + XML for `.slx`/`.mlx`, MAT v5/v6/v7 for `.fig`, opaque bytes for
//! `.p`). See `docs/reverse-formats.md` for the format notes.

use adytum_core::{AdytumError, rt_error};
use serde_json::{Value as Json, json};

/// Error identifier used for malformed or unrecognised format inputs.
pub const FORMAT_ERROR: &str = "Adytum:FormatError";

fn format_err(fmt: &str, msg: impl AsRef<str>) -> AdytumError {
    rt_error(FORMAT_ERROR, format!("{fmt}: {}", msg.as_ref()))
}

fn struct_char_field(st: &adytum_core::StructArray, elem: usize, name: &str) -> Option<String> {
    let slot = st.slot_of(name)?;
    let nf = st.nfields();
    let v = st.data().get(elem * nf + slot)?;
    match v {
        adytum_core::Value::Char(a) => Some(a.as_string()),
        adytum_core::Value::String(a) => a.data().first().cloned(),
        _ => None,
    }
}

fn struct_num_field(st: &adytum_core::StructArray, elem: usize, name: &str) -> Option<Vec<f64>> {
    let slot = st.slot_of(name)?;
    let nf = st.nfields();
    let v = st.data().get(elem * nf + slot)?;
    match v {
        adytum_core::Value::Double(a) => Some(a.data().to_vec()),
        adytum_core::Value::Single(a) => Some(a.data().iter().map(|&x| x as f64).collect()),
        _ => None,
    }
}

/// One line series (xdata, ydata) extracted from a `.fig` figure.
pub type FigLine = (Vec<f64>, Vec<f64>);

/// Extracts (xdata, ydata) lines from a `.fig` figure variable `hgS_070000`.
pub fn fig_lines(path: &std::path::Path) -> Result<Vec<FigLine>, AdytumError> {
    let data = std::fs::read(path).map_err(|e| {
        rt_error(
            "Adytum:FileRead",
            format!("formats: cannot read '{}': {e}", path.display()),
        )
    })?;
    let vars = adytum_mat::read_bytes(&data)
        .map_err(|e| format_err("fig", format!("cannot parse MAT container: {e}")))?;
    let Some((_, adytum_core::Value::Struct(st))) = vars.iter().find(|(n, _)| n == "hgS_070000")
    else {
        return Err(format_err("fig", "no hgS_070000 figure variable"));
    };
    let mut lines = Vec::new();
    if let Some(slot) = st.slot_of("children") {
        if let Some(adytum_core::Value::Struct(cs)) = st.data().get(slot) {
            for i in 0..cs.numel() {
                let ty = struct_char_field(cs, i, "type").unwrap_or_default();
                if ty == "line" {
                    if let (Some(xs), Some(ys)) = (
                        struct_num_field(cs, i, "xdata"),
                        struct_num_field(cs, i, "ydata"),
                    ) {
                        lines.push((xs, ys));
                    }
                }
            }
        }
    }
    Ok(lines)
}

/// Inspects a file on disk and returns a JSON description of its format.
pub fn inspect(path: &std::path::Path) -> Result<Json, AdytumError> {
    let data = std::fs::read(path).map_err(|e| {
        rt_error(
            "Adytum:FileRead",
            format!("formats: cannot read '{}': {e}", path.display()),
        )
    })?;
    inspect_bytes(path, &data)
}

/// Inspects in-memory bytes, using the file path only as a name hint.
pub fn inspect_bytes(path: &std::path::Path, data: &[u8]) -> Result<Json, AdytumError> {
    if data.starts_with(b"MATLAB 5.0 MAT-file") {
        return inspect_mat(path, data);
    }
    if data.starts_with(&[0x89, b'H', b'D', b'F', b'\r', b'\n', 0x1a, b'\n']) {
        return Ok(json!({
            "format": "mat73",
            "container": "hdf5",
            "bytes": data.len(),
        }));
    }
    if data.starts_with(b"PK\x03\x04") || data.starts_with(b"PK\x05\x06") {
        return inspect_zip(path, data);
    }
    if data.starts_with(b"MATLAB P-code") || path.extension().and_then(|e| e.to_str()) == Some("p")
    {
        return inspect_pcode(data);
    }
    let ext = ext_of(path);
    if ext == "sldd" || ext == "mlapp" || ext == "app" {
        return Ok(json!({
            "format": ext,
            "container": "opaque",
            "bytes": data.len(),
            "supported": "identify",
        }));
    }
    Err(format_err("unknown", "unrecognised container magic"))
}

fn ext_of(path: &std::path::Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default()
}

fn inspect_mat(path: &std::path::Path, data: &[u8]) -> Result<Json, AdytumError> {
    let vars = adytum_mat::read_bytes(data)
        .map_err(|e| format_err("mat", format!("cannot parse Level 5 MAT container: {e}")))?;
    let names: Vec<String> = vars.iter().map(|(name, _)| name.clone()).collect();
    let ext = ext_of(path);
    let is_fig = ext == "fig"
        || names
            .iter()
            .any(|n| n == "hgS_070000" || n.starts_with("hgS_"));
    if is_fig {
        let mut children: Vec<Json> = Vec::new();
        if let Some((_, adytum_core::Value::Struct(st))) =
            vars.iter().find(|(n, _)| n == "hgS_070000")
        {
            if let Some(slot) = st.slot_of("children") {
                if let Some(adytum_core::Value::Struct(cs)) = st.data().get(slot) {
                    for i in 0..cs.numel() {
                        let ty = struct_char_field(cs, i, "type").unwrap_or_default();
                        let points = struct_num_field(cs, i, "xdata")
                            .map(|v| v.len())
                            .unwrap_or(0);
                        children.push(json!({"type": ty, "points": points}));
                    }
                }
            }
        }
        let fig_type = vars
            .iter()
            .find(|(name, _)| name == "hgS_070000")
            .and_then(|(_, value)| match value {
                adytum_core::Value::Struct(st) => st
                    .slot_of("type")
                    .map(|slot| adytum_builtins_display(&st.data()[slot])),
                _ => None,
            })
            .unwrap_or_else(|| "figure".to_string());
        return Ok(json!({
            "format": "fig",
            "container": "mat5",
            "variables": names,
            "count": vars.len(),
            "figure_type": fig_type,
            "children": children,
        }));
    }
    Ok(json!({
        "format": "mat",
        "container": "mat5",
        "variables": names,
        "count": vars.len(),
    }))
}

fn adytum_builtins_display(value: &adytum_core::Value) -> String {
    match value {
        adytum_core::Value::Char(a) => a.as_string(),
        adytum_core::Value::String(a) => a.data().first().cloned().unwrap_or_default(),
        other => format!("{:?}", other.class_name()),
    }
}

fn inspect_pcode(data: &[u8]) -> Result<Json, AdytumError> {
    let printable = data
        .iter()
        .take(16)
        .all(|&b| b.is_ascii_graphic() || b.is_ascii_whitespace());
    Ok(json!({
        "format": "p",
        "container": "opaque",
        "bytes": data.len(),
        "header_printable": printable,
        "supported": "identify",
    }))
}

fn zip_text(
    archive: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>,
    name: &str,
) -> Result<String, AdytumError> {
    let mut file = archive
        .by_name(name)
        .map_err(|e| format_err("zip", format!("missing entry '{name}': {e}")))?;
    let mut text = String::new();
    std::io::Read::read_to_string(&mut file, &mut text)
        .map_err(|e| format_err("zip", format!("cannot read '{name}': {e}")))?;
    Ok(text)
}

fn inspect_zip(path: &std::path::Path, data: &[u8]) -> Result<Json, AdytumError> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(data))
        .map_err(|e| format_err("zip", format!("cannot open zip container: {e}")))?;
    let mut names: Vec<String> = Vec::new();
    for i in 0..archive.len() {
        let entry = archive
            .by_index(i)
            .map_err(|e| format_err("zip", format!("bad zip entry: {e}")))?;
        names.push(entry.name().map(|n| n.to_string()).unwrap_or_default());
    }
    if names.iter().any(|n| n.starts_with("simulink/")) {
        let xml = zip_text(&mut archive, "simulink/blockdiagram.xml")?;
        if xml.trim().is_empty() {
            return Err(format_err("slx", "empty simulink/blockdiagram.xml"));
        }
        let blocks = parse_slx_blocks(&xml);
        let lines = parse_slx_lines(&xml);
        let block_count = blocks.len();
        let line_count = lines.len();
        return Ok(json!({
            "format": "slx",
            "entries": names,
            "block_count": block_count,
            "line_count": line_count,
            "blocks": blocks,
            "lines": lines,
        }));
    }
    if names.iter().any(|n| n == "matlab/document.xml") {
        let xml = zip_text(&mut archive, "matlab/document.xml")?;
        let images = names
            .iter()
            .filter(|n| n.starts_with("matlab/") && n.as_str() != "matlab/document.xml")
            .count();
        return Ok(json!({
            "format": "mlx",
            "entries": names,
            "document_bytes": xml.len(),
            "embedded_images": images,
        }));
    }
    let ext = ext_of(path);
    if ext == "mlapp" || ext == "app" || names.iter().any(|n| n.starts_with("appdesigner/")) {
        return Ok(json!({
            "format": if ext == "app" { "app" } else { "mlapp" },
            "container": "zip",
            "entries": names,
            "entry_count": names.len(),
            "supported": "identify",
        }));
    }
    if ext == "sldd" || names.iter().any(|n| n.starts_with("sldd/")) {
        return Ok(json!({
            "format": "sldd",
            "container": "zip",
            "entries": names,
            "entry_count": names.len(),
            "supported": "identify",
        }));
    }
    Err(format_err(
        "zip",
        "zip container is not a recognised .slx or .mlx archive",
    ))
}

/// Parses XML attributes from the opening tag `tag_start..tag_end`.
fn attr(tag: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// Extracts `(name, BlockType)` for each `<Block ...>` element.
fn parse_slx_blocks(xml: &str) -> Vec<Json> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(pos) = rest.find("<Block") {
        let after = &rest[pos..];
        let tag_end = match after.find('>') {
            Some(e) => e,
            None => break,
        };
        let tag = &after[..=tag_end];
        let block_type = attr(tag, "BlockType").unwrap_or_else(|| "unknown".into());
        let name = attr(tag, "Name").unwrap_or_default();
        out.push(json!({ "name": name, "type": block_type }));
        rest = &after[tag_end + 1..];
    }
    out
}

/// Extracts `(src, dst)` pairs from `<P Name="Src">..</P>` / `Dst` elements.
fn parse_slx_lines(xml: &str) -> Vec<Json> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(pos) = rest.find("<Line") {
        let after = &rest[pos..];
        let Some(close) = after.find("</Line>") else {
            break;
        };
        let chunk = &after[..close];
        let src = element_value(chunk, "Src").unwrap_or_default();
        let dst = element_value(chunk, "Dst").unwrap_or_default();
        out.push(json!({ "src": src, "dst": dst }));
        rest = &after[close + "</Line>".len()..];
    }
    out
}

fn element_value(chunk: &str, name: &str) -> Option<String> {
    let open = format!("<P Name=\"{name}\">");
    let start = chunk.find(&open)? + open.len();
    let rest = &chunk[start..];
    let end = rest.find("</P>")?;
    Some(rest[..end].trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_slx_xml_blocks_and_lines() {
        let xml = r#"<System>
            <Block BlockType="Constant" Name="C1"/>
            <Block BlockType="Gain" Name="G1"/>
            <Line><P Name="Src">C1/1</P><P Name="Dst">G1/1</P></Line>
        </System>"#;
        let blocks = parse_slx_blocks(xml);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0]["name"], "C1");
        assert_eq!(blocks[0]["type"], "Constant");
        assert_eq!(blocks[1]["type"], "Gain");
        let lines = parse_slx_lines(xml);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0]["src"], "C1/1");
        assert_eq!(lines[0]["dst"], "G1/1");
    }

    #[test]
    fn rejects_unknown_container() {
        let path = std::path::Path::new("random.bin");
        let err = inspect_bytes(path, b"not a known format at all").unwrap_err();
        assert_eq!(err.kind(), "runtime");
        assert!(err.to_string().contains("Adytum:FormatError"));
    }

    #[test]
    fn pcode_is_identified() {
        let path = std::path::Path::new("x.p");
        let info = inspect_bytes(path, b"MATLAB P-code\x00rest").unwrap();
        assert_eq!(info["format"], "p");
        assert_eq!(info["supported"], "identify");
    }
}
