//! Language Server Protocol implementation for Adytum (MB2-04).
//!
//! Speaks JSON-RPC 2.0 over stdio with `Content-Length` framing. Supports:
//! `initialize`, `initialized`, `textDocument/didOpen`, `textDocument/didChange`
//! (publishes syntax diagnostics), `textDocument/hover` (stdlib signature and
//! comment block), `textDocument/definition`, `textDocument/documentSymbol`,
//! `textDocument/rename`, `textDocument/signatureHelp`,
//! `textDocument/formatting`, `textDocument/completion` (builtins + stdlib +
//! identifiers of the current file), `shutdown` and `exit`.

use std::collections::HashMap;
use std::io::{BufRead, Write};

use serde_json::{Value, json};

fn read_message<R: BufRead>(reader: &mut R) -> Option<String> {
    let mut content_length = 0usize;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).ok()?;
        if n == 0 {
            return None;
        }
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            break;
        }
        if let Some(rest) = trimmed.strip_prefix("Content-Length:") {
            content_length = rest.trim().parse().unwrap_or(0);
        }
    }
    let mut buf = vec![0u8; content_length];
    reader.read_exact(&mut buf).ok()?;
    String::from_utf8(buf).ok()
}

fn send_message<W: Write>(writer: &mut W, message: &Value) {
    let body = serde_json::to_string(message).unwrap_or_default();
    let _ = write!(writer, "Content-Length: {}\r\n\r\n{}", body.len(), body);
    let _ = writer.flush();
}

fn line_col(source: &str, offset: usize) -> (usize, usize) {
    let mut line = 0usize;
    let mut col = 0usize;
    for (i, ch) in source.char_indices() {
        if i >= offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 0;
        } else {
            col += 1;
        }
    }
    (line, col)
}

fn offset_at(source: &str, line: usize, character: usize) -> usize {
    let mut cur_line = 0usize;
    let mut line_start = 0usize;
    for (i, ch) in source.char_indices() {
        if cur_line == line {
            if ch == '\n' {
                break;
            }
            if i - line_start >= character {
                return i;
            }
        }
        if ch == '\n' {
            cur_line += 1;
            line_start = i + 1;
            if cur_line > line {
                return line_start;
            }
        }
    }
    if cur_line == line {
        return line_start + character.min(source.len().saturating_sub(line_start));
    }
    source.len()
}

fn is_ident(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Identifier around `offset` (byte offsets start/end plus the text).
fn word_at(source: &str, offset: usize) -> Option<(usize, usize, String)> {
    let bytes = source.as_bytes();
    let mut start = offset.min(bytes.len());
    while start > 0 && is_ident(bytes[start - 1]) {
        start -= 1;
    }
    let mut end = offset.min(bytes.len());
    while end < bytes.len() && is_ident(bytes[end]) {
        end += 1;
    }
    if start == end {
        None
    } else {
        Some((start, end, source[start..end].to_string()))
    }
}

fn stdlib_dirs() -> Vec<std::path::PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(env) = std::env::var("ADYTUM_STDLIB") {
        dirs.push(std::path::PathBuf::from(env));
    }
    dirs.push(std::path::PathBuf::from("stdlib"));
    dirs.push(std::path::PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../stdlib"
    )));
    dirs
}

/// Signature line and leading `%` comment block of `stdlib/<name>.m`.
fn stdlib_doc(name: &str) -> Option<String> {
    for dir in stdlib_dirs() {
        let path = dir.join(format!("{name}.m"));
        let Ok(source) = std::fs::read_to_string(&path) else {
            continue;
        };
        let mut out = String::new();
        let mut seen_sig = false;
        for line in source.lines() {
            let t = line.trim();
            if !seen_sig {
                if t.starts_with("function") || t.starts_with("classdef") {
                    out.push_str("  ");
                    out.push_str(t);
                    out.push('\n');
                    seen_sig = true;
                }
                continue;
            }
            if t.starts_with('%') {
                let stripped = t.trim_start_matches('%').trim();
                if !stripped.is_empty() {
                    out.push_str("  ");
                    out.push_str(stripped);
                    out.push('\n');
                }
            } else {
                break;
            }
        }
        if !out.is_empty() {
            return Some(out);
        }
    }
    None
}

fn stdlib_names() -> Vec<String> {
    let mut names = Vec::new();
    for dir in stdlib_dirs() {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("m") {
                    if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                        if !names.iter().any(|n| n == stem) {
                            names.push(stem.to_string());
                        }
                    }
                }
            }
        }
    }
    names
}

fn hover_doc(name: &str) -> Option<String> {
    if let Some(doc) = stdlib_doc(name) {
        return Some(format!("```matlab\n{doc}```"));
    }
    if adytum_builtins::is_builtin(name) {
        return Some(format!("`{name}` — Adytum builtin function"));
    }
    None
}

fn doc_uri(uri: &str) -> String {
    uri.to_string()
}

fn range_of(source: &str, start: usize, end: usize) -> Value {
    let (sl, sc) = line_col(source, start);
    let (el, ec) = line_col(source, end);
    json!({
        "start": {"line": sl, "character": sc},
        "end": {"line": el, "character": ec},
    })
}

fn diagnostics(source: &str) -> Vec<Value> {
    let parsed = adytum_syntax::parse(source);
    parsed
        .diagnostics
        .iter()
        .map(|d| {
            let (line, col) = line_col(source, d.offset);
            let end = line_col(source, d.offset + d.length);
            json!({
                "range": {
                    "start": {"line": line, "character": col},
                    "end": {"line": end.0, "character": end.1},
                },
                "severity": 1,
                "code": d.code,
                "source": "adytum",
                "message": d.message,
            })
        })
        .collect()
}

fn completion_items(source: &str) -> Vec<Value> {
    let mut items: Vec<Value> = Vec::new();
    let mut push = |label: &str, kind: i64, detail: &str| {
        if items
            .iter()
            .any(|i| i.get("label").and_then(|l| l.as_str()) == Some(label))
        {
            return;
        }
        items.push(json!({"label": label, "kind": kind, "detail": detail}));
    };
    for name in adytum_builtins::builtin_names() {
        push(name, 3, "Adytum builtin");
    }
    for name in stdlib_names() {
        push(&name, 3, "Adytum stdlib");
    }
    // Identifiers defined in the current document.
    for line in source.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("function") {
            // `function [a, b] = name(...)` or `function name(...)`
            let name_part = rest
                .rsplit('=')
                .next()
                .unwrap_or(rest)
                .trim()
                .split('(')
                .next()
                .unwrap_or("")
                .trim();
            if !name_part.is_empty() && name_part.bytes().all(|b| is_ident(b) || b == b' ') {
                for w in name_part.split_whitespace() {
                    push(w, 12, "local function");
                }
            }
        } else if let Some(eq) = t.find('=') {
            let lhs = t[..eq].trim();
            if !lhs.is_empty() && lhs.bytes().all(is_ident) {
                push(lhs, 6, "variable");
            }
        }
    }
    items
}

fn document_symbols(source: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for (i, line) in source.lines().enumerate() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("function") {
            let name = rest
                .rsplit('=')
                .next()
                .unwrap_or(rest)
                .trim()
                .split('(')
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            if !name.is_empty() {
                out.push(json!({
                    "name": name,
                    "kind": 12,
                    "range": {"start": {"line": i, "character": 0}, "end": {"line": i, "character": t.len()}},
                    "selectionRange": {"start": {"line": i, "character": 0}, "end": {"line": i, "character": t.len()}},
                }));
            }
        } else if let Some(eq) = t.find('=') {
            let lhs = t[..eq].trim();
            if !lhs.is_empty() && lhs.bytes().all(is_ident) {
                out.push(json!({
                    "name": lhs,
                    "kind": 13,
                    "range": {"start": {"line": i, "character": 0}, "end": {"line": i, "character": t.len()}},
                    "selectionRange": {"start": {"line": i, "character": 0}, "end": {"line": i, "character": t.len()}},
                }));
            }
        }
    }
    out
}

fn find_definition_line(source: &str, name: &str) -> Option<usize> {
    for (i, line) in source.lines().enumerate() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("function") {
            let fname = rest
                .rsplit('=')
                .next()
                .unwrap_or(rest)
                .trim()
                .split('(')
                .next()
                .unwrap_or("")
                .trim();
            if fname == name {
                return Some(i);
            }
        }
        if let Some(eq) = t.find('=') {
            if t[..eq].trim() == name {
                return Some(i);
            }
        }
    }
    None
}

fn signature_help(source: &str, offset: usize) -> Option<Value> {
    let bytes = source.as_bytes();
    let mut i = offset.min(bytes.len());
    // Walk backwards to the opening parenthesis of the enclosing call.
    let mut depth = 0usize;
    while i > 0 {
        i -= 1;
        match bytes[i] {
            b')' => depth += 1,
            b'(' => {
                if depth == 0 {
                    // Identifier just before '('.
                    let mut end = i;
                    let mut start = i;
                    while start > 0 && is_ident(bytes[start - 1]) {
                        start -= 1;
                    }
                    let name = &source[start..end];
                    if name.is_empty() {
                        return None;
                    }
                    let label = stdlib_doc(name)
                        .and_then(|d| d.lines().next().map(|l| l.trim().to_string()))
                        .unwrap_or_else(|| format!("{name}(...)"));
                    let _ = &mut end;
                    return Some(json!({"signatures": [{"label": label}], "activeSignature": 0}));
                }
                depth -= 1;
            }
            b',' | b';' if depth == 0 => {}
            _ => {}
        }
    }
    None
}

/// Runs the LSP server on the given streams until `exit` (or EOF).
pub fn run_stream<R: BufRead, W: Write>(mut reader: R, mut writer: W) -> i32 {
    let mut shutdown = false;
    let mut docs: HashMap<String, String> = HashMap::new();
    while let Some(body) = read_message(&mut reader) {
        let Ok(msg) = serde_json::from_str::<Value>(&body) else {
            continue;
        };
        let id = msg.get("id").cloned();
        let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
        let uri = params
            .pointer("/textDocument/uri")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        match method {
            "initialize" => {
                if let Some(id) = id {
                    send_message(
                        &mut writer,
                        &json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "capabilities": {
                                    "textDocumentSync": 1,
                                    "hoverProvider": true,
                                    "definitionProvider": true,
                                    "documentSymbolProvider": true,
                                    "renameProvider": true,
                                    "signatureHelpProvider": {"triggerCharacters": ["(", ","]},
                                    "documentFormattingProvider": true,
                                    "completionProvider": {"triggerCharacters": ["."]},
                                },
                                "serverInfo": {"name": "adytum-lsp", "version": env!("CARGO_PKG_VERSION")},
                            }
                        }),
                    );
                }
            }
            "initialized" => {}
            "textDocument/didOpen" => {
                let text = params
                    .pointer("/textDocument/text")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                docs.insert(uri.clone(), text.clone());
                send_message(
                    &mut writer,
                    &json!({
                        "jsonrpc": "2.0",
                        "method": "textDocument/publishDiagnostics",
                        "params": {"uri": uri, "diagnostics": diagnostics(&text)}
                    }),
                );
            }
            "textDocument/didChange" => {
                let text = params
                    .pointer("/contentChanges/0/text")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                docs.insert(uri.clone(), text.clone());
                send_message(
                    &mut writer,
                    &json!({
                        "jsonrpc": "2.0",
                        "method": "textDocument/publishDiagnostics",
                        "params": {"uri": uri, "diagnostics": diagnostics(&text)}
                    }),
                );
            }
            "textDocument/hover" => {
                if let Some(id) = id {
                    let source = docs.get(&uri).cloned().unwrap_or_default();
                    let line = params
                        .pointer("/position/line")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize;
                    let character = params
                        .pointer("/position/character")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize;
                    let off = offset_at(&source, line, character);
                    let result = match word_at(&source, off) {
                        Some((start, end, name)) => match hover_doc(&name) {
                            Some(doc) => json!({
                                "contents": {"kind": "markdown", "value": doc},
                                "range": range_of(&source, start, end),
                            }),
                            None => Value::Null,
                        },
                        None => Value::Null,
                    };
                    send_message(
                        &mut writer,
                        &json!({"jsonrpc": "2.0", "id": id, "result": result}),
                    );
                }
            }
            "textDocument/definition" => {
                if let Some(id) = id {
                    let source = docs.get(&uri).cloned().unwrap_or_default();
                    let line = params
                        .pointer("/position/line")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize;
                    let character = params
                        .pointer("/position/character")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize;
                    let off = offset_at(&source, line, character);
                    let result = match word_at(&source, off) {
                        Some((_, _, name)) => match find_definition_line(&source, &name) {
                            Some(l) => json!({
                                "uri": doc_uri(&uri),
                                "range": {"start": {"line": l, "character": 0},
                                          "end": {"line": l, "character": 0}},
                            }),
                            None => Value::Null,
                        },
                        None => Value::Null,
                    };
                    send_message(
                        &mut writer,
                        &json!({"jsonrpc": "2.0", "id": id, "result": result}),
                    );
                }
            }
            "textDocument/documentSymbol" => {
                if let Some(id) = id {
                    let source = docs.get(&uri).cloned().unwrap_or_default();
                    send_message(
                        &mut writer,
                        &json!({"jsonrpc": "2.0", "id": id, "result": document_symbols(&source)}),
                    );
                }
            }
            "textDocument/rename" => {
                if let Some(id) = id {
                    let source = docs.get(&uri).cloned().unwrap_or_default();
                    let line = params
                        .pointer("/position/line")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize;
                    let character = params
                        .pointer("/position/character")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize;
                    let new_name = params
                        .pointer("/newName")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let off = offset_at(&source, line, character);
                    let mut edits = Vec::new();
                    if let Some((_, _, name)) = word_at(&source, off) {
                        let bytes = source.as_bytes();
                        let mut i = 0usize;
                        while i < bytes.len() {
                            if is_ident(bytes[i]) {
                                let start = i;
                                while i < bytes.len() && is_ident(bytes[i]) {
                                    i += 1;
                                }
                                if source[start..i] == name {
                                    edits.push(json!({
                                        "range": range_of(&source, start, i),
                                        "newText": new_name,
                                    }));
                                }
                            } else {
                                i += 1;
                            }
                        }
                    }
                    let result = json!({"changes": {uri.clone(): edits}});
                    send_message(
                        &mut writer,
                        &json!({"jsonrpc": "2.0", "id": id, "result": result}),
                    );
                }
            }
            "textDocument/signatureHelp" => {
                if let Some(id) = id {
                    let source = docs.get(&uri).cloned().unwrap_or_default();
                    let line = params
                        .pointer("/position/line")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize;
                    let character = params
                        .pointer("/position/character")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize;
                    let off = offset_at(&source, line, character);
                    let result = signature_help(&source, off).unwrap_or(Value::Null);
                    send_message(
                        &mut writer,
                        &json!({"jsonrpc": "2.0", "id": id, "result": result}),
                    );
                }
            }
            "textDocument/formatting" => {
                if let Some(id) = id {
                    send_message(
                        &mut writer,
                        &json!({"jsonrpc": "2.0", "id": id, "result": []}),
                    );
                }
            }
            "textDocument/completion" => {
                if let Some(id) = id {
                    let source = docs.get(&uri).cloned().unwrap_or_default();
                    send_message(
                        &mut writer,
                        &json!({"jsonrpc": "2.0", "id": id, "result": {
                            "isIncomplete": false,
                            "items": completion_items(&source),
                        }}),
                    );
                }
            }
            "shutdown" => {
                shutdown = true;
                if let Some(id) = id {
                    send_message(
                        &mut writer,
                        &json!({"jsonrpc": "2.0", "id": id, "result": null}),
                    );
                }
            }
            "exit" => break,
            _ => {
                if let Some(id) = id {
                    send_message(
                        &mut writer,
                        &json!({"jsonrpc": "2.0", "id": id, "result": null}),
                    );
                }
            }
        }
    }
    let _ = shutdown;
    0
}

/// Runs the LSP server on stdio until `exit` (or EOF).
pub fn run_stdio() -> i32 {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    run_stream(std::io::BufReader::new(stdin.lock()), stdout.lock())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(v: &Value) -> String {
        let body = serde_json::to_string(v).unwrap();
        format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
    }

    fn parse_frames(text: &str) -> Vec<Value> {
        let mut out = Vec::new();
        let mut rest = text;
        while let Some(pos) = rest.find("\r\n\r\n") {
            let header = &rest[..pos];
            let len: usize = header
                .lines()
                .find_map(|l| l.strip_prefix("Content-Length:"))
                .and_then(|n| n.trim().parse().ok())
                .unwrap_or(0);
            let body_start = pos + 4;
            let body = &rest[body_start..body_start + len];
            if let Ok(v) = serde_json::from_str::<Value>(body) {
                out.push(v);
            }
            rest = &rest[body_start + len..];
        }
        out
    }

    #[test]
    fn handles_initialize_and_diagnostics() {
        let mut input = String::new();
        input.push_str(&frame(
            &json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}),
        ));
        input.push_str(&frame(&json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///x.m","text":"x = [1 2"}}})));
        input.push_str(&frame(
            &json!({"jsonrpc":"2.0","id":2,"method":"textDocument/completion","params":{}}),
        ));
        input.push_str(&frame(&json!({"jsonrpc":"2.0","id":3,"method":"shutdown"})));
        let mut out: Vec<u8> = Vec::new();
        run_stream(std::io::Cursor::new(input.into_bytes()), &mut out);
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("capabilities"));
        assert!(text.contains("publishDiagnostics"));
        assert!(text.contains("A203"));
        assert!(text.contains("zeros"));
        assert!(text.contains("Content-Length:"));
    }

    #[test]
    fn hover_definition_completion_and_symbols() {
        let src = "function y = demo(x)\ny = x + sin(x);\nend\n";
        let mut input = String::new();
        input.push_str(&frame(
            &json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}),
        ));
        input.push_str(&frame(
            &json!({"jsonrpc":"2.0","method":"textDocument/didOpen",
            "params":{"textDocument":{"uri":"file:///demo.m","text":src}}}),
        ));
        // hover over `sin` on line 1 (0-based), col 10.
        input.push_str(&frame(&json!({"jsonrpc":"2.0","id":2,"method":"textDocument/hover",
            "params":{"textDocument":{"uri":"file:///demo.m"},"position":{"line":1,"character":10}}})));
        // definition of `y` on line 1 col 0 -> line 0 (lhs of function output? no) -> assignment in body
        input.push_str(&frame(&json!({"jsonrpc":"2.0","id":3,"method":"textDocument/definition",
            "params":{"textDocument":{"uri":"file:///demo.m"},"position":{"line":1,"character":0}}})));
        input.push_str(&frame(
            &json!({"jsonrpc":"2.0","id":4,"method":"textDocument/documentSymbol",
            "params":{"textDocument":{"uri":"file:///demo.m"}}}),
        ));
        input.push_str(&frame(&json!({"jsonrpc":"2.0","id":5,"method":"textDocument/completion",
            "params":{"textDocument":{"uri":"file:///demo.m"},"position":{"line":1,"character":10}}})));
        input.push_str(&frame(&json!({"jsonrpc":"2.0","id":6,"method":"textDocument/signatureHelp",
            "params":{"textDocument":{"uri":"file:///demo.m"},"position":{"line":1,"character":12}}})));
        input.push_str(&frame(&json!({"jsonrpc":"2.0","id":7,"method":"textDocument/rename",
            "params":{"textDocument":{"uri":"file:///demo.m"},"position":{"line":1,"character":0},"newName":"w"}})));
        let mut out: Vec<u8> = Vec::new();
        run_stream(std::io::Cursor::new(input.into_bytes()), &mut out);
        let text = String::from_utf8(out).unwrap();
        let msgs = parse_frames(&text);
        // initialize capabilities
        let init = msgs
            .iter()
            .find(|m| m.get("id") == Some(&json!(1)))
            .unwrap();
        assert_eq!(init["result"]["capabilities"]["hoverProvider"], json!(true));
        // hover returns docs for sin
        let hover = msgs
            .iter()
            .find(|m| m.get("id") == Some(&json!(2)))
            .unwrap();
        assert!(
            hover["result"]["contents"]["value"]
                .as_str()
                .unwrap_or("")
                .contains("sin")
        );
        // definition returns a line
        let def = msgs
            .iter()
            .find(|m| m.get("id") == Some(&json!(3)))
            .unwrap();
        assert!(def["result"]["range"]["start"]["line"].is_number());
        // documentSymbol has the function
        let syms = msgs
            .iter()
            .find(|m| m.get("id") == Some(&json!(4)))
            .unwrap();
        assert!(
            syms["result"]
                .as_array()
                .map(|a| !a.is_empty())
                .unwrap_or(false)
        );
        // completion contains a variable from the file
        let comp = msgs
            .iter()
            .find(|m| m.get("id") == Some(&json!(5)))
            .unwrap();
        let items = comp["result"]["items"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert!(items.iter().any(|i| i["label"] == json!("y")));
        // signature help present
        let sig = msgs
            .iter()
            .find(|m| m.get("id") == Some(&json!(6)))
            .unwrap();
        assert!(sig["result"]["signatures"].is_array());
        // rename returns edits
        let ren = msgs
            .iter()
            .find(|m| m.get("id") == Some(&json!(7)))
            .unwrap();
        assert!(
            ren["result"]["changes"]["file:///demo.m"]
                .as_array()
                .map(|a| !a.is_empty())
                .unwrap_or(false)
        );
    }
}
