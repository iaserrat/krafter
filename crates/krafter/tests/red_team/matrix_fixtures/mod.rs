//! Inline fixtures for the matrix authz-gap oracle.
//! `/gated/*` is access-controlled (anon denied on GET) yet leaks mutations;
//! `/public/*` is public-by-design (everyone allowed) and must never be flagged.
use crate::common::{Resp, serve};

pub fn start_fixture() -> u16 {
    serve(|req| {
        let (code, location) = route(&req.method, &req.url, req.header("x-user").is_some());
        Resp {
            code,
            body: String::new(),
            headers: location
                .map(|loc| ("Location".to_string(), loc.to_string()))
                .into_iter()
                .collect(),
        }
    })
}

fn route(method: &str, url: &str, has_user: bool) -> (u16, Option<&'static str>) {
    let path = url.split('?').next().unwrap_or(url);
    match path {
        // Public by design: every verb succeeds for everyone, nobody is ever denied.
        p if p.starts_with("/public") => (200, None),
        // Access-controlled: GET gates on X-User, but mutations leak.
        p if p.starts_with("/gated") => gated(method, has_user),
        _ => (404, None),
    }
}

fn gated(method: &str, has_user: bool) -> (u16, Option<&'static str>) {
    match method {
        "GET" if !has_user => (401, None),
        "GET" => (200, None),
        "DELETE" => (200, None),         // authz gap: anon may delete
        "POST" => (303, Some("/gated")), // authz gap surfaced as a redirect (3xx)
        _ => (401, None),                // PUT/PATCH are correctly gated
    }
}
