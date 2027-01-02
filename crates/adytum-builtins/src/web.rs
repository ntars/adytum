//! HTTP/file retrieval builtins: `webread`, `websave`, `urlread`, `urlwrite`.
//!
//! Only `http://`, `https://` and `file://` URLs are accepted. Responses are
//! capped at 8 MiB and requests use a hard 10 second network timeout. Text is
//! decoded according to the response `Content-Type` / URL extension; JSON
//! payloads are decoded into Adytum values for `webread` (matching MATLAB).

use std::path::Path;
use std::time::Duration;

use adytum_core::{AdytumError, CharArray, Value, rt_error};
use ureq::Agent;

const MAX_BODY: usize = 8 * 1024 * 1024;
const MAX_TIMEOUT: Duration = Duration::from_secs(10);

type R = Result<Value, AdytumError>;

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

fn char_value(text: &str) -> Value {
    Value::Char(CharArray::row(text))
}

#[derive(Clone)]
struct Options {
    timeout: Duration,
    headers: Vec<(String, String)>,
    content_type: Option<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            timeout: MAX_TIMEOUT,
            headers: Vec::new(),
            content_type: None,
        }
    }
}

fn parse_options(args: &[Value]) -> Result<Options, AdytumError> {
    if args.len() % 2 != 0 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "web options must be name-value pairs",
        ));
    }
    let mut options = Options::default();
    for pair in args.chunks(2) {
        let name = text_arg(&pair[0], "option name")?;
        let key = name.to_ascii_lowercase();
        let value = &pair[1];
        match key.as_str() {
            "timeout" => {
                let secs = value
                    .as_f64()
                    .filter(|s| s.is_finite() && *s > 0.0)
                    .ok_or_else(|| {
                        rt_error(
                            "Adytum:InvalidArgument",
                            "Timeout must be a positive numeric scalar",
                        )
                    })?;
                let millis = (secs.min(10.0) * 1000.0).max(1.0) as u64;
                options.timeout = Duration::from_millis(millis);
            }
            "useragent" => {
                let agent = text_arg(value, "UserAgent")?;
                options.headers.push(("User-Agent".to_string(), agent));
            }
            "headerfields" => match value {
                Value::Struct(s) => {
                    for (slot, field) in s.fields().iter().enumerate() {
                        let val = text_arg(&s.data()[slot], field)?;
                        options.headers.push((field.clone(), val));
                    }
                }
                Value::Cell(c) => {
                    let items = c.data();
                    if items.len() % 2 != 0 {
                        return Err(rt_error(
                            "Adytum:InvalidArgument",
                            "HeaderFields cell must contain name/value pairs",
                        ));
                    }
                    for pair in items.chunks(2) {
                        let key = text_arg(&pair[0], "header name")?;
                        let val = text_arg(&pair[1], "header value")?;
                        options.headers.push((key, val));
                    }
                }
                _ => {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "HeaderFields must be a struct or cell array",
                    ));
                }
            },
            "contenttype" | "mediatype" => {
                options.content_type = Some(text_arg(value, &name)?);
            }
            "requestmethod" => {
                let method = text_arg(value, "RequestMethod")?;
                if !method.eq_ignore_ascii_case("get") {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "only GET requests are supported",
                    ));
                }
            }
            _ => {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    format!("unknown web option '{name}'"),
                ));
            }
        }
    }
    Ok(options)
}

struct Fetched {
    body: Vec<u8>,
    content_type: Option<String>,
}

fn percent_decode(input: &str) -> Vec<u8> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hi = (bytes[i + 1] as char).to_digit(16);
            let lo = (bytes[i + 2] as char).to_digit(16);
            if let (Some(hi), Some(lo)) = (hi, lo) {
                out.push((hi * 16 + lo) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

fn extension(url: &str) -> String {
    let clean = url.split(['?', '#']).next().unwrap_or(url);
    let file = clean.rsplit('/').next().unwrap_or(clean);
    match file.rsplit_once('.') {
        Some((_, ext)) => ext.to_ascii_lowercase(),
        None => String::new(),
    }
}

fn extension_content_type(ext: &str) -> Option<String> {
    let kind = match ext {
        "json" => "application/json",
        "xml" => "application/xml",
        "txt" => "text/plain",
        "html" | "htm" => "text/html",
        "csv" => "text/csv",
        "js" => "application/javascript",
        "css" => "text/css",
        "md" => "text/markdown",
        _ => return None,
    };
    Some(kind.to_string())
}

fn fetch_file(url: &str) -> Result<Fetched, AdytumError> {
    let rest = &url[7..];
    let rest = if let Some(stripped) = rest.strip_prefix("localhost") {
        stripped
    } else {
        rest
    };
    if rest.is_empty() {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "file URL must contain a path",
        ));
    }
    let decoded = percent_decode(rest);
    let path = String::from_utf8_lossy(&decoded).into_owned();
    let path = Path::new(&path);
    let meta = std::fs::metadata(path).map_err(|e| {
        rt_error(
            "Adytum:Runtime",
            format!("webread: cannot access '{}': {e}", path.display()),
        )
    })?;
    if !meta.is_file() {
        return Err(rt_error(
            "Adytum:Runtime",
            format!("webread: '{}' is not a regular file", path.display()),
        ));
    }
    if meta.len() > MAX_BODY as u64 {
        return Err(rt_error(
            "Adytum:Runtime",
            format!("webread: response exceeds 8 MiB limit ({})", meta.len()),
        ));
    }
    let body = std::fs::read(path).map_err(|e| {
        rt_error(
            "Adytum:Runtime",
            format!("webread: cannot read '{}': {e}", path.display()),
        )
    })?;
    if body.len() > MAX_BODY {
        return Err(rt_error(
            "Adytum:Runtime",
            "webread: response exceeds 8 MiB limit",
        ));
    }
    let content_type = extension_content_type(&extension(url));
    Ok(Fetched { body, content_type })
}

fn fetch_http(url: &str, options: &Options) -> Result<Fetched, AdytumError> {
    let config = Agent::config_builder()
        .timeout_global(Some(MAX_TIMEOUT))
        .timeout_connect(Some(MAX_TIMEOUT))
        .timeout_per_read(Some(MAX_TIMEOUT))
        .http_status_as_error(false)
        .max_redirects(5)
        .build();
    let agent = Agent::new_with_config(config);
    let mut request = agent.get(url);
    for (name, value) in &options.headers {
        request = request.header(name.as_str(), value.as_str());
    }
    let mut response = request.call().map_err(|e| {
        rt_error(
            "Adytum:Runtime",
            format!("webread: request failed for {url}: {e}"),
        )
    })?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(rt_error(
            "Adytum:Runtime",
            format!("webread: HTTP status {status} for {url}"),
        ));
    }
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
        .or_else(|| options.content_type.clone())
        .or_else(|| extension_content_type(&extension(url)));
    let body = response
        .body_mut()
        .with_config()
        .limit(MAX_BODY as u64)
        .read_to_vec()
        .map_err(|e| {
            let message = match &e {
                ureq::Error::BodyExceedsLimit(_) => {
                    "webread: response exceeds 8 MiB limit".to_string()
                }
                _ => format!("webread: failed to read response body: {e}"),
            };
            rt_error("Adytum:Runtime", message)
        })?;
    Ok(Fetched { body, content_type })
}

fn validate_scheme(url: &str, context: &str) -> Result<(), AdytumError> {
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("file://")
    {
        return Ok(());
    }
    Err(rt_error(
        "Adytum:InvalidArgument",
        format!("{context}: unsupported URL scheme in '{url}'"),
    ))
}

fn fetch(url: &str, options: &Options) -> Result<Fetched, AdytumError> {
    validate_scheme(url, "webread")?;
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return fetch_http(url, options);
    }
    fetch_file(url)
}

fn charset_of(content_type: &str) -> Option<String> {
    let lower = content_type.to_ascii_lowercase();
    for part in lower.split(';').skip(1) {
        let part = part.trim();
        if let Some(value) = part.strip_prefix("charset=") {
            return Some(value.trim_matches(['"', '\'']).to_string());
        }
    }
    None
}

fn decode_utf16(bytes: &[u8], little: bool) -> String {
    let mut units = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks_exact(2) {
        let value = if little {
            u16::from_le_bytes([pair[0], pair[1]])
        } else {
            u16::from_be_bytes([pair[0], pair[1]])
        };
        units.push(value);
    }
    String::from_utf16_lossy(&units)
}

fn decode_text(body: &[u8], content_type: Option<&str>) -> String {
    let mut bytes = body;
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        bytes = &bytes[3..];
    }
    let charset = content_type
        .and_then(charset_of)
        .unwrap_or_else(|| "utf-8".to_string());
    match charset.as_str() {
        "utf-16le" | "utf16le" => decode_utf16(bytes, true),
        "utf-16be" | "utf16be" => decode_utf16(bytes, false),
        "iso-8859-1" | "iso8859-1" | "latin1" | "latin-1" | "windows-1252" => {
            bytes.iter().map(|b| char::from(*b)).collect()
        }
        "us-ascii" | "ascii" => bytes.iter().map(|b| char::from(*b)).collect(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn is_json_content(url: &str, content_type: Option<&str>) -> bool {
    if let Some(ct) = content_type {
        let lower = ct.to_ascii_lowercase();
        if lower.contains("json") {
            return true;
        }
    }
    extension(url) == "json"
}

fn decode_body(url: &str, fetched: &Fetched, options: &Options) -> Result<Value, AdytumError> {
    let ct = options
        .content_type
        .as_deref()
        .or(fetched.content_type.as_deref());
    if is_json_content(url, ct) {
        let text = decode_text(&fetched.body, ct);
        return crate::json::jsondecode(&[char_value(&text)]).map_err(|err| {
            rt_error(
                "Adytum:Runtime",
                format!("webread: invalid JSON response from {url}: {err}"),
            )
        });
    }
    Ok(char_value(&decode_text(&fetched.body, ct)))
}

/// `txt = webread(url, ...)`: fetch a URL (or `file://` path) as text, or
/// decode JSON into Adytum values.
pub fn webread(args: &[Value]) -> R {
    let url = args
        .first()
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "not enough input arguments"))
        .and_then(|v| text_arg(v, "webread url"))?;
    let options = parse_options(&args[1..])?;
    let fetched = fetch(&url, &options)?;
    decode_body(&url, &fetched, &options)
}

/// `websave(filename, url, ...)`: download raw response bytes and save them.
pub fn websave(args: &[Value]) -> R {
    if args.len() < 2 {
        return Err(rt_error("Adytum:InvalidCall", "not enough input arguments"));
    }
    let filename = text_arg(&args[0], "websave filename")?;
    let url = text_arg(&args[1], "websave url")?;
    let options = parse_options(&args[2..])?;
    let fetched = fetch(&url, &options)?;
    std::fs::write(&filename, &fetched.body).map_err(|e| {
        rt_error(
            "Adytum:Runtime",
            format!("websave: cannot write '{filename}': {e}"),
        )
    })?;
    Ok(char_value(&filename))
}

/// `[str, status] = urlread(url, ...)`: legacy text fetch alias. Fetch
/// failures return `''` with status `0`; argument errors still throw.
pub fn urlread(args: &[Value]) -> Result<Vec<Value>, AdytumError> {
    let url = args
        .first()
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "not enough input arguments"))
        .and_then(|v| text_arg(v, "urlread url"))?;
    if let Some(second) = args.get(1) {
        let method = text_arg(second, "urlread method")?;
        if method.eq_ignore_ascii_case("get") || method.eq_ignore_ascii_case("post") {
            if method.eq_ignore_ascii_case("post") {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    "urlread: only GET is supported",
                ));
            }
            let mut target = url;
            if let Some(params) = args.get(2) {
                let params = text_arg(params, "urlread params")?;
                if !params.is_empty() {
                    target.push(if target.contains('?') { '&' } else { '?' });
                    target.push_str(&params);
                }
            }
            validate_scheme(&target, "urlread")?;
            let options = parse_options(&args[3..])?;
            return Ok(urlread_fetch(&target, &options));
        }
    }
    validate_scheme(&url, "urlread")?;
    let options = parse_options(&args[1..])?;
    Ok(urlread_fetch(&url, &options))
}

fn urlread_fetch(url: &str, options: &Options) -> Vec<Value> {
    match fetch(url, options) {
        Ok(fetched) => {
            let ct = options
                .content_type
                .as_deref()
                .or(fetched.content_type.as_deref());
            let text = decode_text(&fetched.body, ct);
            vec![char_value(&text), Value::scalar(1.0)]
        }
        Err(_) => vec![char_value(""), Value::scalar(0.0)],
    }
}

/// `[filename, status] = urlwrite(url, filename, ...)`: legacy save alias.
/// Fetch/write failures return `''` with status `0`.
pub fn urlwrite(args: &[Value]) -> Result<Vec<Value>, AdytumError> {
    if args.len() < 2 {
        return Err(rt_error("Adytum:InvalidCall", "not enough input arguments"));
    }
    let url = text_arg(&args[0], "urlwrite url")?;
    let filename = text_arg(&args[1], "urlwrite filename")?;
    validate_scheme(&url, "urlwrite")?;
    let options = parse_options(&args[2..])?;
    let ok = match fetch(&url, &options) {
        Ok(fetched) => std::fs::write(&filename, &fetched.body).is_ok(),
        Err(_) => false,
    };
    if ok {
        Ok(vec![char_value(&filename), Value::scalar(1.0)])
    } else {
        Ok(vec![char_value(""), Value::scalar(0.0)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use adytum_core::Dims;
    use std::io::{Read as _, Write as _};
    use std::net::TcpListener;

    #[test]
    fn reads_json_from_file_url() {
        let dir = std::env::temp_dir().join(format!("adytum-web-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("data.json");
        std::fs::write(&path, "{\"name\":\"alpha\",\"value\":3}").unwrap();
        let url = format!("file://{}", path.display());
        let value = webread(&[char_value(&url)]).unwrap();
        match value {
            Value::Struct(s) => {
                assert_eq!(s.dims(), &Dims::scalar());
                let name = s.slot_of("name").unwrap();
                assert_eq!(s.data()[name], char_value("alpha"));
                let idx = s.slot_of("value").unwrap();
                assert_eq!(s.data()[idx], Value::scalar(3.0));
            }
            other => panic!("unexpected {other:?}"),
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn reads_http_json_from_loopback() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            stream
                .write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 13\r\nConnection: close\r\n\r\n{\"a\":1,\"b\":2}",
                )
                .unwrap();
        });
        let url = format!("http://{addr}/data");
        let value = webread(&[char_value(&url)]).unwrap();
        server.join().unwrap();
        match value {
            Value::Struct(s) => {
                let a = s.slot_of("a").unwrap();
                let b = s.slot_of("b").unwrap();
                assert_eq!(s.data()[a], Value::scalar(1.0));
                assert_eq!(s.data()[b], Value::scalar(2.0));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn websave_and_urlwrite_write_bytes() {
        let dir = std::env::temp_dir().join(format!("adytum-web-save-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("src.txt");
        std::fs::write(&src, "hello web").unwrap();
        let src_url = format!("file://{}", src.display());
        let dst = dir.join("dst.txt");
        websave(&[char_value(&dst.to_string_lossy()), char_value(&src_url)]).unwrap();
        assert_eq!(std::fs::read_to_string(&dst).unwrap(), "hello web");
        let dst2 = dir.join("dst2.txt");
        let values =
            urlwrite(&[char_value(&src_url), char_value(&dst2.to_string_lossy())]).unwrap();
        assert_eq!(values[1], Value::scalar(1.0));
        assert_eq!(std::fs::read_to_string(&dst2).unwrap(), "hello web");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
