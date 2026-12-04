//! Inline fixtures for the params status-class negative control.
//! `/flaky` alternates 200/503 with a CONSTANT body (no param reacts) so a
//! status-class oracle without a noisy guard mints false findings.
//! `/reflect` flakes status too but echoes the canary when `debug=` is present,
//! proving a genuinely reacting param is still detected on a noisy endpoint.
use crate::common::{Resp, serve};
use std::sync::atomic::{AtomicU32, Ordering};

const FLAKY_MODULUS: u32 = 2;
const OK: u16 = 200;
const UNAVAILABLE: u16 = 503;

pub fn start_fixture() -> u16 {
    let counter = AtomicU32::new(0);
    serve(move |req| {
        let n = counter.fetch_add(1, Ordering::SeqCst);
        let (code, body) = route(&req.url, n);
        Resp {
            code,
            body,
            headers: vec![("Content-Type".into(), "text/plain".into())],
        }
    })
}

// Status alternates per request; body length is constant so the body_fp/len
// noisy detector alone would miss the flakiness. Only `/reflect` echoes input.
fn route(url: &str, n: u32) -> (u16, String) {
    let code = if n.is_multiple_of(FLAKY_MODULUS) {
        OK
    } else {
        UNAVAILABLE
    };
    let path = url.split('?').next().unwrap_or(url);
    match path {
        "/reflect" => (code, reflect_body(url)),
        _ => (code, "constant body padding xxxxxxxxxx".into()),
    }
}

// Echo the injected `debug=` value so the canary reflects (constant length pad
// keeps len-bucket stable for non-reacting params).
fn reflect_body(url: &str) -> String {
    let echoed = url
        .split('?')
        .nth(1)
        .unwrap_or("")
        .split('&')
        .find_map(|kv| kv.strip_prefix("debug="))
        .unwrap_or("none");
    format!("constant body echo={echoed} xxxxxxxxxx")
}
