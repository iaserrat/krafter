//! Safe CORS fixture: the cors oracle's negative control.
use crate::common::{Resp, serve};

// Safe own-origin allowlist: always answers with its OWN origin + credentials,
// never reflects the probe origin (evil/null/subdomain). Must be CLEARED.
pub fn start_safe_cors_server() -> u16 {
    serve(|req| Resp {
        code: if req.method == "OPTIONS" { 204 } else { 200 },
        body: String::new(),
        headers: [
            ("Content-Type", "text/plain; charset=UTF-8"),
            ("Access-Control-Allow-Origin", "https://app.example.com"),
            ("Access-Control-Allow-Credentials", "true"),
            ("Access-Control-Allow-Methods", "GET, POST"),
        ]
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .into(),
    })
}
