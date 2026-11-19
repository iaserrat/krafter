//! Waiting for a published port to answer: the stack is up when one health path
//! returns 200.

use std::time::{Duration, Instant};

/// Paths a dev stack commonly answers on.
pub(super) const PATHS: &[&str] = &["/", "/health", "/healthz", "/api/health"];
const HEALTH_TIMEOUT_MS: u64 = 2_000;
const BOOT_TIMEOUT_S: u64 = 180;
const POLL_S: u64 = 1;

/// The base URL of the first health path that answers on `port`.
pub(super) fn wait(port: u16) -> Option<String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_millis(HEALTH_TIMEOUT_MS))
        .build()
        .ok()?;
    let deadline = Instant::now() + Duration::from_secs(BOOT_TIMEOUT_S);
    while Instant::now() < deadline {
        for path in PATHS {
            let url = format!("http://127.0.0.1:{port}{path}");
            if let Ok(response) = client.get(&url).send()
                && response.status().is_success()
            {
                return Some(format!("http://127.0.0.1:{port}"));
            }
        }
        std::thread::sleep(Duration::from_secs(POLL_S));
    }
    None
}
