//! Inline fixtures for the gql batch oracle's negative control.
//! `/batch-errors` returns a 2-element array where EVERY element is an error
//! with no executed `data` (batch rejected). `/vuln` is a real GraphQL server:
//! introspection returns schema types and a batch returns per-element `data`.
use crate::common::{Resp, serve};

pub fn start_fixture() -> u16 {
    serve(|req| {
        let path = req.url.split('?').next().unwrap_or("/");
        Resp {
            code: 200,
            body: route(path, &String::from_utf8_lossy(&req.body)),
            headers: vec![("Content-Type".into(), "application/json".into())],
        }
    })
}

// A request body starting with '[' is a batch; otherwise a single operation.
fn route(path: &str, body: &str) -> String {
    let is_batch = body.trim_start().starts_with('[');
    match path {
        "/batch-errors" => batch_errors().into(),
        "/vuln" if is_batch => vuln_batch().into(),
        "/vuln" => vuln_single().into(),
        _ => r#"{"errors":[{"message":"not found"}]}"#.into(),
    }
}

// Two-element array, every element a pure error with null/absent data.
fn batch_errors() -> &'static str {
    r#"[{"data":null,"errors":[{"message":"x"}]},{"data":null,"errors":[{"message":"y"}]}]"#
}

fn vuln_batch() -> &'static str {
    r#"[{"data":{"__typename":"Query"}},{"data":{"__schema":{"types":[{"name":"Query"}]}}}]"#
}

fn vuln_single() -> &'static str {
    r#"{"data":{"__schema":{"types":[{"name":"Query"},{"name":"User"}]}}}"#
}
