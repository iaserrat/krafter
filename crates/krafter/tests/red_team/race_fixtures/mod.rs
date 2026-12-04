//! Fixtures for the race oracle's negative control, on the shared per-connection server.
//! `/locked` is idempotent: every concurrent winner gets the SAME 200 body
//! (one real effect). `/nolock` double-spends: each winner gets a DISTINCT body.
use crate::common::{Resp, serve};
use std::sync::atomic::{AtomicU32, Ordering};

pub fn start_fixture() -> u16 {
    let counter = AtomicU32::new(0);
    serve(move |req| Resp {
        code: 200,
        body: route(&req.url, &counter),
        headers: vec![],
    })
}

// Both paths answer 200 to every attempt, so a success-count oracle trips both.
// The effect (body) is what distinguishes a locked endpoint from a double-spend.
fn route(url: &str, counter: &AtomicU32) -> String {
    let path = url.split('?').next().unwrap_or(url);
    match path {
        "/locked" => r#"{"redeemed":true,"order":"ORD-1"}"#.into(),
        "/nolock" => {
            let n = counter.fetch_add(1, Ordering::SeqCst);
            format!(r#"{{"redeemed":true,"order":"ORD-{n}"}}"#)
        }
        _ => r#"{"error":"not found"}"#.into(),
    }
}
