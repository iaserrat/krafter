//! Redirect fixture: `/vuln` sends `Location` to the `next` parameter (open
//! redirect); every other path redirects to the relative `/home` (safe).
use crate::common::{Resp, serve};

pub fn start_redirect_fixture() -> u16 {
    serve(|req| {
        let url = &req.url;
        let next = url
            .split('?')
            .nth(1)
            .and_then(|q| q.split('&').find_map(|p| p.strip_prefix("next=")))
            .map(|v| v.to_string())
            .unwrap_or_default();
        let location = if url.starts_with("/vuln") {
            next
        } else {
            "/home".to_string()
        };
        Resp {
            code: 302,
            body: String::new(),
            headers: vec![("Location".into(), location)],
        }
    })
}
