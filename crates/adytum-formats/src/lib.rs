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
    let header: String = data
        .iter()
        .take(16)
        .map(|&b| {
            if b.is_ascii_graphic() || b == b' ' {
                b as char
            } else {
                '.'
            }
        })
        .collect();
    Ok(json!({
        "format": "p",
        "container": "opaque",
        "bytes": data.len(),
        "header_printable": printable,
        "p_meta": {
            "header": header,
            "magic": data.starts_with(b"MATLAB P-code"),
            "words": data.len() / 4,
        },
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

/// Extracts `<w:t>` text runs from a Live Script `document.xml`.
fn mlx_text(xml: &str) -> String {
    let mut out = String::new();
    let mut rest = xml;
    while let Some(pos) = rest.find("<w:t") {
        let after = &rest[pos..];
        let Some(gt) = after.find('>') else { break };
        let content = &after[gt + 1..];
        let Some(end) = content.find("</w:t>") else {
            break;
        };
        out.push_str(&content[..end]);
        if let Some(p) = after[gt + 1 + end..].find("</w:p>") {
            out.push('\n');
            rest = &after[gt + 1 + end + p + 6..];
        } else {
            rest = &after[gt + 1 + end + 6..];
        }
    }
    out
}

fn fig_value_json(v: &adytum_core::Value) -> Json {
    match v {
        adytum_core::Value::Double(a) => json!({
            "class": "double",
            "dims": a.dims().as_slice(),
            "values": a.data(),
        }),
        adytum_core::Value::Char(a) => json!({"class": "char", "text": a.as_string()}),
        adytum_core::Value::String(a) => {
            json!({"class": "string", "text": a.data().first().cloned().unwrap_or_default()})
        }
        adytum_core::Value::Struct(st) => {
            if st.numel() <= 1 {
                fig_tree(st, 0)
            } else {
                let n = st.numel().min(64);
                let arr: Vec<Json> = (0..n).map(|i| fig_tree(st, i)).collect();
                json!({"class": "struct", "count": st.numel(), "elements": arr})
            }
        }
        other => json!({"class": other.class_name()}),
    }
}

fn fig_tree(st: &adytum_core::StructArray, elem: usize) -> Json {
    let nf = st.nfields();
    let mut map = serde_json::Map::new();
    for (slot, name) in st.fields().iter().enumerate() {
        if let Some(v) = st.data().get(elem * nf + slot) {
            map.insert(name.clone(), fig_value_json(v));
        }
    }
    Json::Object(map)
}

/// Self-authored `.p` byte disassembly view (A-72): 16-byte hex/ASCII rows
/// for the first 1024 bytes plus a printable string table (runs >= 4 chars,
/// scanned in the first 64 KB).
pub fn pcode_disasm(path: &std::path::Path) -> Result<Json, AdytumError> {
    let data = std::fs::read(path).map_err(|e| {
        rt_error(
            "Adytum:FileRead",
            format!("formats: cannot read '{}': {e}", path.display()),
        )
    })?;
    let limit = data.len().min(1024);
    let mut lines = Vec::new();
    let mut off = 0usize;
    while off < limit {
        let end = (off + 16).min(limit);
        let chunk = &data[off..end];
        let mut hex = String::new();
        for (i, b) in chunk.iter().enumerate() {
            if i > 0 {
                hex.push(' ');
            }
            hex.push_str(&format!("{b:02x}"));
        }
        let ascii: String = chunk
            .iter()
            .map(|&b| {
                if (0x20..0x7f).contains(&b) {
                    b as char
                } else {
                    '.'
                }
            })
            .collect();
        lines.push(json!({"offset": off, "hex": hex, "ascii": ascii}));
        off = end;
    }
    let scan = data.len().min(64 * 1024);
    let mut strings: Vec<String> = Vec::new();
    let mut cur = String::new();
    for &b in &data[..scan] {
        if (0x20..0x7f).contains(&b) {
            cur.push(b as char);
        } else {
            if cur.len() >= 4 {
                strings.push(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
        }
    }
    if cur.len() >= 4 {
        strings.push(cur);
    }
    Ok(json!({
        "format": "p",
        "bytes": data.len(),
        "truncated": data.len() > limit,
        "lines": lines,
        "strings": strings,
    }))
}

/// Extracts renderable `.fig` children: `line`/`bar` (xdata/ydata) and `text`
/// (`string`) items.
pub fn fig_items(path: &std::path::Path) -> Result<Vec<Json>, AdytumError> {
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
    let mut items = Vec::new();
    if let Some(slot) = st.slot_of("children") {
        if let Some(adytum_core::Value::Struct(cs)) = st.data().get(slot) {
            for i in 0..cs.numel() {
                let ty = struct_char_field(cs, i, "type").unwrap_or_default();
                match ty.as_str() {
                    "line" | "bar" => {
                        if let (Some(xs), Some(ys)) = (
                            struct_num_field(cs, i, "xdata"),
                            struct_num_field(cs, i, "ydata"),
                        ) {
                            items.push(json!({"type": ty, "x": xs, "y": ys}));
                        }
                    }
                    "text" => {
                        let text = struct_char_field(cs, i, "string")
                            .or_else(|| struct_char_field(cs, i, "String"))
                            .unwrap_or_default();
                        if !text.is_empty() {
                            items.push(json!({"type": "text", "string": text}));
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(items)
}

/// Extracts rich content from `path` into `out_dir` (A-72).
///
/// Writes per-format files and returns a JSON summary of what was exported:
/// `.mlx` → `code.m`, `outputs.json`, `images/`; `.slx` → `model.json`;
/// `.fig` → `figure.json`; `.p` → `p-meta.json`; `.mlapp`/`.app`/`.sldd` →
/// `entries.json`.
pub fn extract_to(path: &std::path::Path, out_dir: &std::path::Path) -> Result<Json, AdytumError> {
    let data = std::fs::read(path).map_err(|e| {
        rt_error(
            "Adytum:FileRead",
            format!("formats: cannot read '{}': {e}", path.display()),
        )
    })?;
    let info = inspect_bytes(path, &data)?;
    let fmt = info
        .get("format")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    std::fs::create_dir_all(out_dir).map_err(|e| {
        rt_error(
            "Adytum:FileWrite",
            format!("formats: cannot create {}: {e}", out_dir.display()),
        )
    })?;
    let write = |name: &str, body: &[u8]| -> Result<(), AdytumError> {
        std::fs::write(out_dir.join(name), body).map_err(|e| {
            rt_error(
                "Adytum:FileWrite",
                format!("formats: cannot write {name}: {e}"),
            )
        })
    };
    let summary = match fmt.as_str() {
        "mlx" => {
            let mut archive = zip::ZipArchive::new(std::io::Cursor::new(data.as_slice()))
                .map_err(|e| format_err("mlx", format!("cannot open zip: {e}")))?;
            let xml = zip_text(&mut archive, "matlab/document.xml")?;
            let code = mlx_text(&xml);
            if code.is_empty() {
                return Err(format_err("mlx", "no text runs in matlab/document.xml"));
            }
            write("code.m", code.as_bytes())?;
            let mut images = Vec::new();
            let mut names: Vec<String> = Vec::new();
            for i in 0..archive.len() {
                if let Ok(entry) = archive.by_index(i) {
                    if let Ok(n) = entry.name() {
                        names.push(n.to_string());
                    }
                }
            }
            names.sort();
            for name in names {
                if name.starts_with("matlab/") && name != "matlab/document.xml" {
                    let mut file = archive
                        .by_name(&name)
                        .map_err(|e| format_err("mlx", format!("cannot read '{name}': {e}")))?;
                    let mut bytes = Vec::new();
                    std::io::Read::read_to_end(&mut file, &mut bytes)
                        .map_err(|e| format_err("mlx", format!("cannot read '{name}': {e}")))?;
                    let base = name.rsplit('/').next().unwrap_or("image");
                    let img_dir = out_dir.join("images");
                    std::fs::create_dir_all(&img_dir).map_err(|e| {
                        rt_error("Adytum:FileWrite", format!("cannot create images/: {e}"))
                    })?;
                    std::fs::write(img_dir.join(base), &bytes).map_err(|e| {
                        rt_error(
                            "Adytum:FileWrite",
                            format!("cannot write image {base}: {e}"),
                        )
                    })?;
                    images.push(format!("images/{base}"));
                }
            }
            let outputs = json!({"outputs": [], "code_bytes": code.len(), "images": images});
            write(
                "outputs.json",
                serde_json::to_string_pretty(&outputs).unwrap().as_bytes(),
            )?;
            json!({"format": "mlx", "code": "code.m", "outputs": "outputs.json", "images": images})
        }
        "slx" => {
            let body = json!({
                "blocks": info.get("blocks").cloned().unwrap_or(Json::Null),
                "lines": info.get("lines").cloned().unwrap_or(Json::Null),
            });
            let text = serde_json::to_string_pretty(&body).unwrap();
            write("model.json", text.as_bytes())?;
            json!({"format": "slx", "model": "model.json",
                   "block_count": info.get("block_count"), "line_count": info.get("line_count")})
        }
        "fig" => {
            let lines = fig_lines(path)?;
            let mut tree = Json::Null;
            if let Ok(vars) = adytum_mat::read_bytes(&data) {
                if let Some((_, adytum_core::Value::Struct(st))) =
                    vars.iter().find(|(n, _)| n == "hgS_070000")
                {
                    tree = fig_tree(st, 0);
                }
            }
            let body = json!({
                "children": info.get("children").cloned().unwrap_or(Json::Null),
                "lines": lines.iter().map(|(xs, ys)| json!({"x": xs, "y": ys})).collect::<Vec<_>>(),
                "tree": tree,
            });
            let text = serde_json::to_string_pretty(&body).unwrap();
            write("figure.json", text.as_bytes())?;
            json!({"format": "fig", "figure": "figure.json", "line_count": lines.len(), "has_tree": !tree.is_null()})
        }
        "p" => {
            let body = info.get("p_meta").cloned().unwrap_or(Json::Null);
            let text = serde_json::to_string_pretty(&body).unwrap();
            write("p-meta.json", text.as_bytes())?;
            json!({"format": "p", "meta": "p-meta.json"})
        }
        "mlapp" | "app" | "sldd" => {
            let body = json!({"entries": info.get("entries").cloned().unwrap_or(Json::Null),
                              "format": fmt});
            let text = serde_json::to_string_pretty(&body).unwrap();
            write("entries.json", text.as_bytes())?;
            let mut wrote_model = false;
            if (fmt == "mlapp" || fmt == "app")
                && data.starts_with(b"PK\x03\x04")
                && let Ok(mut archive) = zip::ZipArchive::new(std::io::Cursor::new(data.as_slice()))
            {
                if let Ok(model) = zip_text(&mut archive, "appdesigner/appModel.json") {
                    write("app-model.json", model.as_bytes())?;
                    wrote_model = true;
                }
            }
            if wrote_model {
                json!({"format": fmt, "entries": "entries.json", "model": "app-model.json"})
            } else {
                json!({"format": fmt, "entries": "entries.json"})
            }
        }
        other => {
            return Err(format_err(
                other,
                "no rich extractor for this format (identify only)",
            ));
        }
    };
    Ok(summary)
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
