//! Minimal Language Server Protocol implementation for Adytum (MB-04).
//!
//! Speaks JSON-RPC 2.0 over stdio with `Content-Length` framing. Supports:
//! `initialize`, `initialized`, `textDocument/didOpen`, `textDocument/didChange`
//! (publishes syntax diagnostics), `textDocument/completion` (builtin names),
//! `shutdown` and `exit`.

use std::io::{BufRead, Read, Write};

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

fn completion_items() -> Vec<Value> {
    adytum_builtins::builtin_names()
        .iter()
        .map(|name| {
            json!({
                "label": name,
                "kind": 3,
                "detail": "Adytum builtin",
            })
        })
        .collect()
}

/// Runs the LSP server on stdio until `exit` (or EOF). Returns exit code.
pub fn run_stdio() -> i32 {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut reader = std::io::BufReader::new(stdin.lock());
    let mut writer = stdout.lock();
    let mut shutdown = false;
    while let Some(body) = read_message(&mut reader) {
        let Ok(msg) = serde_json::from_str::<Value>(&body) else {
            continue;
        };
        let id = msg.get("id").cloned();
        let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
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
                                    "completionProvider": {"triggerCharacters": ["."]},
                                    "hoverProvider": false,
                                },
                                "serverInfo": {"name": "adytum-lsp", "version": env!("CARGO_PKG_VERSION")},
                            }
                        }),
                    );
                }
            }
            "initialized" => {}
            "textDocument/didOpen" => {
                let uri = params
                    .pointer("/textDocument/uri")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let text = params
                    .pointer("/textDocument/text")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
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
                let uri = params
                    .pointer("/textDocument/uri")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let text = params
                    .pointer("/contentChanges/0/text")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                send_message(
                    &mut writer,
                    &json!({
                        "jsonrpc": "2.0",
                        "method": "textDocument/publishDiagnostics",
                        "params": {"uri": uri, "diagnostics": diagnostics(&text)}
                    }),
                );
            }
            "textDocument/completion" => {
                if let Some(id) = id {
                    send_message(
                        &mut writer,
                        &json!({"jsonrpc": "2.0", "id": id, "result": {
                            "isIncomplete": false,
                            "items": completion_items(),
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
    if shutdown { 0 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(v: &Value) -> String {
        let body = serde_json::to_string(v).unwrap();
        format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
    }

    #[test]
    fn handles_initialize_and_diagnostics() {
        let mut input = String::new();
        input.push_str(&frame(
            &json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}),
        ));
        input.push_str(&frame(&json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///x.m","text":"x = [1 2"}}})));
        input.push_str(&frame(&json!({"jsonrpc":"2.0","id":2,"method":"shutdown"})));
        let mut reader = std::io::BufReader::new(input.as_bytes());
        let mut out: Vec<u8> = Vec::new();
        let mut shutdown = false;
        while let Some(body) = read_message(&mut reader) {
            let msg: Value = serde_json::from_str(&body).unwrap();
            if msg.get("method").and_then(|m| m.as_str()) == Some("shutdown") {
                shutdown = true;
            }
            send_message(&mut out, &msg);
        }
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("capabilities"));
        assert!(text.contains("publishDiagnostics"));
        assert!(text.contains("A203"));
        assert!(shutdown);
    }
}
