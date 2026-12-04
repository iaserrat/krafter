//! Reflecting-vs-nonreflecting fixtures for the static-mode reflection oracle.
//! `/safe` returns a CONSTANT body that contains the payload substring but never
//! echoes the query. `/reflect` echoes the `q=` query value into the body.
use crate::common::{Resp, serve};

const CONSTANT_BODY: &str = "welcome to the <admin> dashboard, please sign in";

pub fn start_fixture() -> u16 {
    serve(|req| Resp {
        code: 200,
        body: route(&req.url),
        headers: vec![("Content-Type".into(), "text/plain".into())],
    })
}

fn route(url: &str) -> String {
    let path = url.split('?').next().unwrap_or(url);
    match path {
        // Constant body: contains the payload substring but ignores input entirely.
        "/safe" => CONSTANT_BODY.to_string(),
        // Genuine reflection: echoes the decoded q= value back into the body.
        "/reflect" => format!("results for: {}", query_value(url, "q")),
        _ => "not found".to_string(),
    }
}

fn query_value(url: &str, key: &str) -> String {
    url.split('?')
        .nth(1)
        .unwrap_or("")
        .split('&')
        .filter_map(|p| p.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| percent_decode(v))
        .unwrap_or_default()
}

/// A real framework decodes the query before echoing it; without this the fixture
/// would echo `%3Cadmin%3E`, which proves nothing about the sink.
fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(byte) => {
                        out.push(byte);
                        i += 3;
                    }
                    Err(_) => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            byte => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
