//! XML document builtins: `xmlread` / `xmlwrite`.
//!
//! The DOM is a self-developed Adytum struct representation (not a Java DOM):
//! every element node is a scalar struct with fields `Name` (char),
//! `Attributes` (struct whose field names are the attribute names in source
//! order/case), `Children` (struct array of child nodes, empty when there are
//! no children) and `Text` (char, concatenated direct text content).
//! `xmlread` ignores the XML declaration, comments, processing instructions
//! and doctype declarations; malformed XML and unsupported input types fail
//! with `Adytum:InvalidFileId` / `Adytum:InvalidArgument`.

use adytum_core::{AdytumError, CharArray, Dims, StructArray, Value, rt_error};
use quick_xml::Reader;
use quick_xml::events::Event;

const MAX_XML_BYTES: usize = 16 * 1024 * 1024;
const NODE_FIELDS: [&str; 4] = ["Name", "Attributes", "Children", "Text"];

type R = Result<Value, AdytumError>;

fn node_fields() -> Vec<String> {
    NODE_FIELDS.iter().map(|s| (*s).to_string()).collect()
}

fn char_value(text: &str) -> Value {
    Value::Char(CharArray::row(text))
}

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

fn xml_err(id: &str, message: impl Into<String>) -> AdytumError {
    rt_error(id, format!("xmlread: {}", message.into()))
}

#[derive(Debug, Clone)]
struct XmlNode {
    name: String,
    attrs: Vec<(String, String)>,
    children: Vec<XmlNode>,
    text: String,
}

impl XmlNode {
    fn new(name: String, attrs: Vec<(String, String)>) -> Self {
        Self {
            name,
            attrs,
            children: Vec::new(),
            text: String::new(),
        }
    }

    fn finish(&mut self) {
        if !self.children.is_empty() {
            if self.text.trim().is_empty() {
                self.text.clear();
            } else {
                self.text = self.text.trim().to_string();
            }
        }
    }
}

fn attrs_value(attrs: &[(String, String)]) -> Value {
    let fields: Vec<String> = attrs.iter().map(|(k, _)| k.clone()).collect();
    let data: Vec<Value> = attrs.iter().map(|(_, v)| char_value(v)).collect();
    // A scalar struct with zero fields is still a valid 1x1 struct.
    Value::Struct(StructArray::from_column_major(Dims::scalar(), fields, data))
}

fn children_value(children: &[XmlNode]) -> Value {
    if children.is_empty() {
        return Value::Struct(StructArray::from_column_major(
            Dims::matrix(0, 0),
            node_fields(),
            Vec::new(),
        ));
    }
    let mut data = Vec::with_capacity(children.len() * NODE_FIELDS.len());
    for child in children {
        data.extend(node_fields_values(child));
    }
    Value::Struct(StructArray::from_column_major(
        Dims::matrix(1, children.len()),
        node_fields(),
        data,
    ))
}

fn node_fields_values(node: &XmlNode) -> [Value; 4] {
    [
        char_value(&node.name),
        attrs_value(&node.attrs),
        children_value(&node.children),
        char_value(&node.text),
    ]
}

fn node_to_value(node: &XmlNode) -> Value {
    let values = node_fields_values(node);
    Value::Struct(StructArray::from_column_major(
        Dims::scalar(),
        node_fields(),
        values.to_vec(),
    ))
}

fn start_node(
    event: &quick_xml::events::BytesStart<'_>,
    error_id: &str,
) -> Result<XmlNode, AdytumError> {
    let name = String::from_utf8_lossy(event.name().as_ref()).into_owned();
    if name.is_empty() {
        return Err(xml_err(error_id, "empty element name"));
    }
    let mut attrs = Vec::new();
    for attr in event.attributes() {
        let attr = attr.map_err(|e| xml_err(error_id, format!("invalid attribute: {e}")))?;
        let key = String::from_utf8_lossy(attr.key.as_ref()).into_owned();
        let value = attr
            .normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .map_err(|e| xml_err(error_id, format!("invalid attribute value: {e}")))?;
        attrs.push((key, value.into_owned()));
    }
    Ok(XmlNode::new(name, attrs))
}

fn resolve_entity(reference: &str) -> Option<String> {
    if let Some(hex) = reference.strip_prefix("#x") {
        return u32::from_str_radix(hex, 16)
            .ok()
            .and_then(char::from_u32)
            .map(|ch| ch.to_string());
    }
    if let Some(dec) = reference.strip_prefix('#') {
        return dec
            .parse::<u32>()
            .ok()
            .and_then(char::from_u32)
            .map(|ch| ch.to_string());
    }
    quick_xml::escape::resolve_predefined_entity(reference).map(str::to_owned)
}

fn parse_xml(text: &str, error_id: &str) -> Result<XmlNode, AdytumError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut reader = Reader::from_str(text);
    reader.config_mut().trim_text(false);
    let mut stack: Vec<XmlNode> = Vec::new();
    let mut root: Option<XmlNode> = None;

    loop {
        let event = reader
            .read_event()
            .map_err(|e| xml_err(error_id, format!("malformed XML: {e}")))?;
        match event {
            Event::Start(start) => {
                if stack.is_empty() && root.is_some() {
                    return Err(xml_err(error_id, "multiple root elements"));
                }
                stack.push(start_node(&start, error_id)?);
            }
            Event::Empty(start) => {
                let node = start_node(&start, error_id)?;
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else {
                    if root.is_some() {
                        return Err(xml_err(error_id, "multiple root elements"));
                    }
                    root = Some(node);
                }
            }
            Event::End(end) => {
                let name = String::from_utf8_lossy(end.name().as_ref()).into_owned();
                let mut node = stack.pop().ok_or_else(|| {
                    xml_err(error_id, format!("unexpected closing tag </{name}>"))
                })?;
                if node.name != name {
                    return Err(xml_err(
                        error_id,
                        format!("mismatched closing tag </{name}> for <{}>", node.name),
                    ));
                }
                node.finish();
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else {
                    if root.is_some() {
                        return Err(xml_err(error_id, "multiple root elements"));
                    }
                    root = Some(node);
                }
            }
            Event::Text(text) => {
                let decoded = text
                    .decode()
                    .map_err(|e| xml_err(error_id, format!("invalid text content: {e}")))?;
                if let Some(parent) = stack.last_mut() {
                    parent.text.push_str(&decoded);
                } else if !decoded.trim().is_empty() {
                    return Err(xml_err(error_id, "text outside the root element"));
                }
            }
            Event::CData(data) => {
                let decoded = data
                    .decode()
                    .map_err(|e| xml_err(error_id, format!("invalid CDATA content: {e}")))?;
                if let Some(parent) = stack.last_mut() {
                    parent.text.push_str(&decoded);
                } else if !decoded.trim().is_empty() {
                    return Err(xml_err(error_id, "text outside the root element"));
                }
            }
            Event::GeneralRef(reference) => {
                let raw = reference
                    .decode()
                    .map_err(|e| xml_err(error_id, format!("invalid entity reference: {e}")))?;
                let resolved = resolve_entity(&raw)
                    .ok_or_else(|| xml_err(error_id, format!("unknown XML entity &{raw};")))?;
                if let Some(parent) = stack.last_mut() {
                    parent.text.push_str(&resolved);
                } else if !resolved.trim().is_empty() {
                    return Err(xml_err(error_id, "text outside the root element"));
                }
            }
            Event::Comment(_) | Event::Decl(_) | Event::PI(_) | Event::DocType(_) => {}
            Event::Eof => break,
        }
    }

    if !stack.is_empty() {
        let open = stack
            .last()
            .map(|node| node.name.clone())
            .unwrap_or_default();
        return Err(xml_err(error_id, format!("unclosed element <{open}>")));
    }
    root.ok_or_else(|| xml_err(error_id, "empty XML document"))
}

/// `doc = xmlread(filename)` or `xmlread(xml_string)`.
pub fn xmlread(args: &[Value]) -> R {
    if args.is_empty() {
        return Err(rt_error("Adytum:InvalidCall", "not enough input arguments"));
    }
    if args.len() > 1 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "xmlread: expected one filename or XML string",
        ));
    }
    let input = text_arg(&args[0], "xmlread input")?;
    let trimmed = input.trim_start_matches('\u{feff}').trim_start();
    let (text, error_id) = if trimmed.starts_with('<') {
        if input.len() > MAX_XML_BYTES {
            return Err(xml_err(
                "Adytum:InvalidArgument",
                "XML string exceeds 16 MiB limit",
            ));
        }
        (input.clone(), "Adytum:InvalidArgument")
    } else {
        let meta = std::fs::metadata(&input).map_err(|e| {
            xml_err(
                "Adytum:InvalidFileId",
                format!("cannot open '{input}': {e}"),
            )
        })?;
        if meta.len() > MAX_XML_BYTES as u64 {
            return Err(xml_err(
                "Adytum:InvalidFileId",
                format!("file exceeds 16 MiB limit ({})", meta.len()),
            ));
        }
        let bytes = std::fs::read(&input).map_err(|e| {
            xml_err(
                "Adytum:InvalidFileId",
                format!("cannot read '{input}': {e}"),
            )
        })?;
        if bytes.len() > MAX_XML_BYTES {
            return Err(xml_err("Adytum:InvalidFileId", "file exceeds 16 MiB limit"));
        }
        let text = String::from_utf8(bytes).map_err(|_| {
            xml_err(
                "Adytum:InvalidFileId",
                format!("'{input}' is not valid UTF-8"),
            )
        })?;
        (text, "Adytum:InvalidFileId")
    };
    let node = parse_xml(&text, error_id)?;
    Ok(node_to_value(&node))
}

fn valid_xml_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_alphabetic() || c == '_' || c == ':' => {}
        _ => return false,
    }
    chars.all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':'))
}

fn escape_text(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(c),
        }
    }
}

fn escape_attr(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            '\t' => out.push_str("&#9;"),
            _ => out.push(c),
        }
    }
}

fn field_value<'a>(node: &'a StructArray, elem: usize, name: &str) -> Option<&'a Value> {
    let slot = node.slot_of(name)?;
    node.data().get(elem * node.nfields() + slot)
}

fn optional_text(value: Option<&Value>, context: &str) -> Result<String, AdytumError> {
    match value {
        None => Ok(String::new()),
        Some(Value::Char(a)) => Ok(a.as_string()),
        Some(Value::String(a)) if a.numel() == 1 => Ok(a.data()[0].clone()),
        Some(_) => Err(rt_error(
            "Adytum:InvalidArgument",
            format!("xmlwrite: {context} must be a char or string scalar"),
        )),
    }
}

fn struct_is_empty(value: &Value) -> bool {
    matches!(value, Value::Double(a) if a.numel() == 0)
        || matches!(value, Value::Char(a) if a.numel() == 0)
        || matches!(value, Value::Cell(a) if a.numel() == 0)
        || matches!(value, Value::Struct(a) if a.numel() == 0)
}

fn serialize_element(node: &StructArray, elem: usize, out: &mut String) -> Result<(), AdytumError> {
    if elem >= node.numel() {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "xmlwrite: invalid struct element index",
        ));
    }
    let name = optional_text(field_value(node, elem, "Name"), "element Name")?;
    if !valid_xml_name(&name) {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            format!("xmlwrite: invalid XML element name '{name}'"),
        ));
    }
    out.push('<');
    out.push_str(&name);

    if let Some(attrs_value) = field_value(node, elem, "Attributes") {
        if !struct_is_empty(attrs_value) {
            match attrs_value {
                Value::Struct(attrs) if attrs.numel() == 1 => {
                    for (slot, attr_name) in attrs.fields().iter().enumerate() {
                        if !valid_xml_name(attr_name) {
                            return Err(rt_error(
                                "Adytum:InvalidArgument",
                                format!("xmlwrite: invalid XML attribute name '{attr_name}'"),
                            ));
                        }
                        let attr_value = optional_text(
                            attrs.data().get(slot),
                            &format!("attribute '{attr_name}'"),
                        )?;
                        out.push(' ');
                        out.push_str(attr_name);
                        out.push_str("=\"");
                        escape_attr(&attr_value, out);
                        out.push('"');
                    }
                }
                _ => {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "xmlwrite: Attributes must be a scalar struct",
                    ));
                }
            }
        }
    }

    let text = optional_text(field_value(node, elem, "Text"), "element Text")?;
    let children_value = field_value(node, elem, "Children");
    let has_children = match children_value {
        None => false,
        Some(v) if struct_is_empty(v) => false,
        Some(Value::Struct(children)) => children.numel() > 0,
        Some(Value::Cell(children)) => children.numel() > 0,
        Some(Value::Double(children)) => children.numel() > 0,
        Some(_) => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "xmlwrite: Children must be a struct array or cell array",
            ));
        }
    };

    if text.is_empty() && !has_children {
        out.push_str("/>");
        return Ok(());
    }
    out.push('>');
    if !text.is_empty() {
        escape_text(&text, out);
    }
    if let Some(children_value) = children_value {
        match children_value {
            Value::Struct(children) => {
                for child_elem in 0..children.numel() {
                    serialize_element(children, child_elem, out)?;
                }
            }
            Value::Cell(children) => {
                for child in children.data() {
                    match child {
                        Value::Struct(child_struct) if child_struct.numel() == 1 => {
                            serialize_element(child_struct, 0, out)?;
                        }
                        _ => {
                            return Err(rt_error(
                                "Adytum:InvalidArgument",
                                "xmlwrite: each child must be a scalar node struct",
                            ));
                        }
                    }
                }
            }
            Value::Double(children) if children.numel() == 0 => {}
            _ => {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    "xmlwrite: Children must be a struct array or cell array",
                ));
            }
        }
    }
    out.push_str("</");
    out.push_str(&name);
    out.push('>');
    Ok(())
}

fn serialize_document(doc: &Value) -> Result<String, AdytumError> {
    match doc {
        Value::Struct(node) if node.numel() == 1 => {
            let mut out = String::new();
            serialize_element(node, 0, &mut out)?;
            Ok(out)
        }
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            "xmlwrite: document must be a scalar node struct",
        )),
    }
}

/// `xmlwrite(filename, doc)` writes an XML file; `xmlwrite(doc)` returns the
/// XML text as a char row.
pub fn xmlwrite(args: &[Value]) -> R {
    if args.is_empty() {
        return Err(rt_error("Adytum:InvalidCall", "not enough input arguments"));
    }
    if args.len() > 2 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "xmlwrite: expected (doc) or (filename, doc)",
        ));
    }
    if args.len() == 1 {
        let xml = serialize_document(&args[0])?;
        return Ok(char_value(&xml));
    }
    let filename = text_arg(&args[0], "xmlwrite filename")?;
    let xml = serialize_document(&args[1])?;
    std::fs::write(&filename, xml.as_bytes()).map_err(|e| {
        rt_error(
            "Adytum:InvalidFileId",
            format!("xmlwrite: cannot write '{filename}': {e}"),
        )
    })?;
    Ok(char_value(&filename))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &Value) -> String {
        match value {
            Value::Char(a) => a.as_string(),
            other => panic!("not char: {other:?}"),
        }
    }

    #[test]
    fn reads_dom_and_roundtrips() {
        let xml = "<?xml version=\"1.0\"?>\n<!-- c --><root id=\"7\"><item flag=\"yes\">alpha</item><empty/></root>";
        let doc = xmlread(&[char_value(xml)]).unwrap();
        match &doc {
            Value::Struct(s) => {
                let name = s.slot_of("Name").unwrap();
                assert_eq!(text(&s.data()[name]), "root");
                let attrs = s.slot_of("Attributes").unwrap();
                match &s.data()[attrs] {
                    Value::Struct(a) => {
                        let id = a.slot_of("id").unwrap();
                        assert_eq!(text(&a.data()[id]), "7");
                    }
                    other => panic!("attrs not struct: {other:?}"),
                }
                let children = s.slot_of("Children").unwrap();
                match &s.data()[children] {
                    Value::Struct(c) => {
                        assert_eq!(c.dims(), &Dims::matrix(1, 2));
                        let first = field_value(c, 0, "Text").unwrap();
                        assert_eq!(text(first), "alpha");
                    }
                    other => panic!("children not struct: {other:?}"),
                }
            }
            other => panic!("doc not struct: {other:?}"),
        }
        let xml_out = xmlwrite(std::slice::from_ref(&doc)).unwrap();
        let out_text = text(&xml_out);
        assert_eq!(
            out_text,
            "<root id=\"7\"><item flag=\"yes\">alpha</item><empty/></root>"
        );
        let again = xmlread(&[xml_out]).unwrap();
        let xml_again = xmlwrite(&[again]).unwrap();
        assert_eq!(text(&xml_again), out_text);
    }

    #[test]
    fn rejects_malformed_and_missing_files() {
        let bad = xmlread(&[char_value("<root><a></root>")]).unwrap_err();
        assert!(matches!(bad, AdytumError::Runtime { id, .. } if id == "Adytum:InvalidArgument"));
        let missing = xmlread(&[char_value("/nonexistent/adytum-missing.xml")]).unwrap_err();
        assert!(matches!(missing, AdytumError::Runtime { id, .. } if id == "Adytum:InvalidFileId"));
        let empty = xmlread(&[char_value("")]).unwrap_err();
        assert!(matches!(empty, AdytumError::Runtime { id, .. } if id == "Adytum:InvalidFileId"));
    }

    #[test]
    fn file_roundtrip_and_escaping() {
        let dir = std::env::temp_dir().join(format!("adytum-xml-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let doc = xmlread(&[char_value("<root a=\"x&amp;y\">hello &lt;world&gt;</root>")]).unwrap();
        let path = dir.join("out.xml");
        let saved = xmlwrite(&[char_value(&path.to_string_lossy()), doc]).unwrap();
        assert_eq!(text(&saved), path.to_string_lossy());
        let doc2 = xmlread(&[char_value(&path.to_string_lossy())]).unwrap();
        let xml2 = xmlwrite(&[doc2]).unwrap();
        assert_eq!(
            text(&xml2),
            "<root a=\"x&amp;y\">hello &lt;world&gt;</root>"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
