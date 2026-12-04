use crate::common::{Resp, serve};

// Spawn a server whose handler maps path -> (code, body).
pub fn spawn(handler: fn(&str) -> (u16, String)) -> u16 {
    serve(move |req| {
        let (code, body) = handler(&req.url);
        Resp {
            code,
            body,
            headers: vec![("Content-Type".into(), "text/html".into())],
        }
    })
}

// SPA catch-all: 200 for everything, body length varies a lot per path (echoes
// the path many times), so per-path bodies cross len-bucket boundaries.
pub fn spa_catch_all(url: &str) -> (u16, String) {
    (200, format!("<html><body>{}</body></html>", url.repeat(12)))
}

// Protected: unknown -> 404, /admin -> 401. Both bodies are the SAME length so
// the status-class + len-bucket signature collapses them identically.
pub fn protected(url: &str) -> (u16, String) {
    let path = url.split('?').next().unwrap_or(url);
    if path == "/admin" {
        (401, "AAAAAAAAAAAAAAAAAAAAAAAA".into())
    } else {
        (404, "BBBBBBBBBBBBBBBBBBBBBBBB".into())
    }
}
