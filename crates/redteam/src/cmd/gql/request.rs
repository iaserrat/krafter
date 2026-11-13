use crate::{cmd, config::Ctx, http};

// A GraphQL server returns 200 even for refused operations; the real signal is
// whether the response carries executed `data`, not the HTTP status.
pub fn has_data(body: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .is_some_and(|v| value_has_data(&v))
}

// One operation executed iff it carries a non-null `data` field.
pub fn value_has_data(v: &serde_json::Value) -> bool {
    v.get("data").is_some_and(|d| !d.is_null())
}

pub fn gql_request(
    ctx: &Ctx,
    url: &str,
    method: &str,
    body: &str,
    extra: &[(String, String)],
) -> anyhow::Result<http::RequestSpec> {
    let header_strs: Vec<String> = extra.iter().map(|(k, v)| format!("{k}: {v}")).collect();
    let mut spec = cmd::base_spec(ctx, method, url, &header_strs, Some(body.to_string()))?;
    spec.headers.push(http::RequestHeader::Text(
        "Content-Type".into(),
        "application/json".into(),
    ));
    Ok(spec)
}

pub(crate) const INTROSPECTION_QUERY: &str =
    r#"query { __schema { types { name fields { name } } } }"#;
