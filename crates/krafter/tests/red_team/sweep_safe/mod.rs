//! SAFE per-user-scoped fixture for the sweep IDOR oracle's negative control.
//! Each record is owned by exactly one user; an actor reads only its own,
//! every other id is 403, and anon (no X-User) is always denied.
use crate::common::{Resp, serve};

pub fn start_fixture() -> u16 {
    serve(|req| {
        let mut r = record(&req.url, req.header("x-user").as_deref());
        r.headers
            .push(("Content-Type".into(), "application/json".into()));
        r
    })
}

// Owner of record id N is the user whose name hashes to N's parity:
// odd ids -> "A", even ids -> "B". Only the owner may read; nobody else can.
fn record(url: &str, user: Option<&str>) -> Resp {
    let id = url.rsplit('/').next().unwrap_or("0");
    let user = match user {
        Some(u) => u,
        None => {
            return Resp {
                code: 401,
                body: r#"{"error":"auth required"}"#.into(),
                headers: vec![],
            };
        }
    };
    let owner = owner_of(id);
    if user != owner {
        return Resp {
            code: 403,
            body: r#"{"error":"forbidden"}"#.into(),
            headers: vec![],
        };
    }
    Resp {
        code: 200,
        body: format!(r#"{{"id":"{id}","owner":"{owner}","data":"private {owner} {id}"}}"#),
        headers: vec![],
    }
}

fn owner_of(id: &str) -> &'static str {
    match id.bytes().next_back() {
        Some(b) if (b - b'0') % 2 == 1 => "A",
        _ => "B",
    }
}
