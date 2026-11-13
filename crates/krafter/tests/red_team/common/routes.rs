//! Routes for the shared fixture server started by `start_server`.
use super::server::Resp;

fn json(code: u16, body: &str) -> Resp {
    Resp {
        code,
        body: body.into(),
        headers: vec![ct("application/json")],
    }
}
fn ct(value: &str) -> (String, String) {
    ("Content-Type".into(), value.into())
}
pub(super) fn handle(
    method: &str,
    url: &str,
    origin: Option<String>,
    user: Option<String>,
) -> Resp {
    let (path, query) = url
        .split_once('?')
        .map_or((url, None), |(p, q)| (p, Some(q)));
    match path {
        p if p.starts_with("/records/") => records(method, p, user),
        "/echo" => echo(query),
        "/cors" => cors(origin),
        "/secure" => secure(),
        "/admin" => Resp {
            code: 200,
            body: "<html>admin panel</html>".into(),
            headers: vec![ct("text/html")],
        },
        "/.env" => Resp {
            code: 200,
            body: "SECRET=hunter2\nDB_PASS=p4ss".into(),
            headers: vec![ct("text/plain")],
        },
        _ => json(404, r#"{"error":"not found"}"#),
    }
}

fn records(method: &str, path: &str, user: Option<String>) -> Resp {
    if method == "DELETE" {
        return json(200, r#"{"deleted":true}"#);
    }
    if user.is_none() {
        return json(401, r#"{"error":"auth required"}"#);
    }
    let id = path.rsplit('/').next().unwrap_or("0");
    json(
        200,
        &format!(r#"{{"id":"{id}","owner_id":2,"ssn":"000-00-{id}","data":"rec {id}"}}"#),
    )
}
fn echo(query: Option<&str>) -> Resp {
    for kv in query.unwrap_or("").split('&') {
        if let Some(value) = kv.strip_prefix("debug=") {
            return Resp {
                code: 200,
                body: format!("debug mode: {value}"),
                headers: vec![ct("text/plain")],
            };
        }
    }
    Resp {
        code: 200,
        body: "ok".into(),
        headers: vec![ct("text/plain")],
    }
}

// Broken CORS: reflects the caller's Origin and allows credentials.
fn cors(origin: Option<String>) -> Resp {
    let mut r = json(200, r#"{"ok":true}"#);
    r.headers.push((
        "Access-Control-Allow-Origin".into(),
        origin.unwrap_or_else(|| "*".into()),
    ));
    r.headers
        .push(("Access-Control-Allow-Credentials".into(), "true".into()));
    r
}

// All security headers present + one insecure cookie.
fn secure() -> Resp {
    let mut r = json(200, r#"{"ok":true}"#);
    let extra = [
        ("Strict-Transport-Security", "max-age=63072000"),
        ("Content-Security-Policy", "default-src 'self'"),
        ("X-Frame-Options", "DENY"),
        ("X-Content-Type-Options", "nosniff"),
        ("Set-Cookie", "sid=abc"),
    ];
    extra
        .iter()
        .for_each(|(k, v)| r.headers.push(((*k).into(), (*v).into())));
    r
}
