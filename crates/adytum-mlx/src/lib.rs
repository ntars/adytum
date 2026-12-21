//! Minimal MATLAB Live Script (`.mlx`) support (M6+).
//!
//! `.mlx` is an OPC package (ZIP) containing XML parts. This crate implements
//! the practical round trip: extract embedded `.m` code from `matlab/document.xml`
//! (code paragraphs are stored as `<w:t>` runs inside `matlab:...` elements)
//! and write a minimal `.mlx` whose document contains the `.m` source as text.
//!
//! Images, interactive controls and rendered outputs are not handled.

use std::io::{Read, Write};
use std::path::Path;

use adytum_core::{AdytumError, rt_error};

fn err(msg: impl Into<String>) -> AdytumError {
    rt_error("Adytum:Mlx", msg)
}

const DOCUMENT_PART: &str = "matlab/document.xml";
const CONTENT_TYPES: &str = "[Content_Types].xml";
const RELS: &str = "_rels/.rels";

/// Reads the embedded `.m` code of an `.mlx` file.
///
/// Code paragraphs in MATLAB's document.xml are wrapped in
/// `<w:p ...><w:r><w:t xml:space="preserve">CODE</w:t></w:r></w:p>` inside a
/// `<matlab:...>` element; this function extracts every `<w:t>` text in
/// document order, concatenated by lines, which reconstructs the code for
/// files produced by MATLAB and by [`write_mlx`].
pub fn read_mlx(path: &Path) -> Result<String, AdytumError> {
    let file = std::fs::File::open(path)
        .map_err(|e| err(format!("cannot open {}: {e}", path.display())))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| err(format!("invalid .mlx zip: {e}")))?;
    let mut document = String::new();
    {
        let mut entry = archive
            .by_name(DOCUMENT_PART)
            .map_err(|e| err(format!("missing {DOCUMENT_PART}: {e}")))?;
        entry
            .read_to_string(&mut document)
            .map_err(|e| err(format!("cannot read document.xml: {e}")))?;
    }
    Ok(extract_code(&document))
}

/// Extracts text from `<w:t>` runs in document order, joining runs of the
/// same paragraph without separators and paragraphs with newlines.
pub fn extract_code(document: &str) -> String {
    let mut out = String::new();
    let mut rest = document;
    let mut in_paragraph = false;
    while let Some(t_start) = rest.find("<w:t") {
        // Paragraph boundary before this run.
        let p_start = rest[..t_start].rfind("<w:p");
        let p_end = rest[..t_start].rfind("</w:p>");
        let new_para = match (p_start, p_end) {
            (Some(ps), Some(pe)) => ps > pe,
            (Some(_), None) => true,
            _ => false,
        };
        if new_para && in_paragraph {
            out.push('\n');
        }
        if new_para {
            in_paragraph = true;
        }
        let after = &rest[t_start..];
        let text_start = match after.find('>') {
            Some(i) => i + 1,
            None => break,
        };
        let text_rest = &after[text_start..];
        let text_end = match text_rest.find("</w:t>") {
            Some(i) => i,
            None => break,
        };
        out.push_str(&unescape_xml(&text_rest[..text_end]));
        rest = &text_rest[text_end + 6..];
    }
    out
}

fn unescape_xml(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Writes a minimal `.mlx` containing `code` as a code paragraph.
pub fn write_mlx(path: &Path, code: &str) -> Result<(), AdytumError> {
    let file = std::fs::File::create(path)
        .map_err(|e| err(format!("cannot create {}: {e}", path.display())))?;
    let mut archive = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    archive
        .start_file(CONTENT_TYPES, opts)
        .map_err(|e| err(format!("zip: {e}")))?;
    archive
        .write_all(
            br#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="xml" ContentType="application/xml"/>
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Override PartName="/matlab/document.xml" ContentType="application/vnd.mathworks.matlab.livecode.document"/>
</Types>"#,
        )
        .map_err(|e| err(format!("zip: {e}")))?;
    archive
        .start_file(RELS, opts)
        .map_err(|e| err(format!("zip: {e}")))?;
    archive
        .write_all(
            br#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.mathworks.com/livecode/2014/relationships/document" Target="matlab/document.xml"/>
</Relationships>"#,
        )
        .map_err(|e| err(format!("zip: {e}")))?;
    archive
        .start_file(DOCUMENT_PART, opts)
        .map_err(|e| err(format!("zip: {e}")))?;
    let mut document = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:matlab="http://schemas.mathworks.com/livecode/2014">
<w:body>"#,
    );
    for line in code.lines() {
        document.push_str(&format!(
            "<w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
            escape_xml(line)
        ));
    }
    document.push_str("</w:body></w:document>");
    archive
        .write_all(document.as_bytes())
        .map_err(|e| err(format!("zip: {e}")))?;
    archive.finish().map_err(|e| err(format!("zip: {e}")))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_code_from_runs_and_paragraphs() {
        let doc = r#"<w:body><w:p><w:r><w:t xml:space="preserve">x = 1;</w:t></w:r></w:p><w:p><w:r><w:t>y = x + 2;</w:t></w:r></w:p></w:body>"#;
        assert_eq!(extract_code(doc), "x = 1;\ny = x + 2;");
    }

    #[test]
    fn xml_entities_roundtrip() {
        let original = "a = 1 < 2 && c;";
        let escaped = escape_xml(original);
        assert_eq!(unescape_xml(&escaped), original);
    }

    #[test]
    fn mlx_roundtrip() {
        let dir = std::env::temp_dir().join(format!("adytum_mlx_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("test.mlx");
        let code = "x = 1;\ny = x + 2;\ndisp(y)";
        write_mlx(&path, code).unwrap();
        assert_eq!(read_mlx(&path).unwrap(), code);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
