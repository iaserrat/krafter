//! Inline fixtures for the timing oracle, driven via the `{VAR}` body.
//! `/login` is constant-time: identical sub-ms work for ANY value (must CLEAR).
//! `/enum` leaks: it does extra sub-ms work ONLY for the valid value, a
//! microsecond-scale delta that ms-resolution truncates to 0 (must FLAG).
use crate::common::{Resp, serve};
use std::hint::black_box;

const VALID: &str = "alice";
// Busy-loop iteration counts tuned to ~hundreds of microseconds, well under 1ms.
const BASE_WORK: u64 = 60_000;
const LEAK_WORK: u64 = 240_000;

pub fn start_fixture() -> u16 {
    serve(|req| {
        let path = req.url.split('?').next().unwrap_or("/");
        spin(work_for(path, &String::from_utf8_lossy(&req.body)));
        Resp {
            code: 200,
            body: r#"{"ok":true}"#.into(),
            headers: vec![("Content-Type".into(), "application/json".into())],
        }
    })
}

// `/enum` spends extra cycles only when the submitted value is valid (a non-
// constant-time compare leak); `/login` spends the same cycles for every value.
fn work_for(path: &str, body: &str) -> u64 {
    let is_valid = body.contains(VALID);
    match path {
        "/enum" if is_valid => BASE_WORK + LEAK_WORK,
        _ => BASE_WORK,
    }
}

// Deterministic CPU work; black_box prevents the optimizer from eliding it.
fn spin(iters: u64) {
    let mut acc: u64 = 0;
    for i in 0..iters {
        acc = acc.wrapping_add(black_box(i).wrapping_mul(2_654_435_761));
    }
    black_box(acc);
}
