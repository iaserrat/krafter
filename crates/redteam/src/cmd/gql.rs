//! `krafter red-team gql` — GraphQL security probe. Tests introspection exposure,
//! query batching, alias-based rate-limit bypass, and GET-based queries.

use crate::cmd::ledger::row::{COULD_NOT_REPRODUCE, INCONCLUSIVE, LIKELY, PROVEN, Verdict};
use crate::config::Ctx;
use crate::{cmd, http, util};
use serde_json::json;

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let extra = util::parse_headers(&args.headers);
    let client = ctx.client_for(None)?;
    let url = format!("{}{}", args.url.trim_end_matches('/'), args.endpoint);
    let mut findings = GqlFindings {
        introspection_enabled: false,
        field_count: 0,
        batching_enabled: false,
        alias_accepted: false,
        alias_count: 0,
        get_query_enabled: false,
        responded: false,
        issues: Vec::new(),
    };
    if args.introspection {
        let (enabled, fields) = introspect(&client, ctx, &url, &extra).await?;
        findings.introspection_enabled = enabled;
        findings.field_count = fields;
    }
    if args.batching {
        findings.batching_enabled = batch(&client, ctx, &url, &extra).await?;
    }
    if args.aliasing {
        let (accepted, count) = alias_bypass(
            &client,
            ctx,
            &url,
            args.alias_count.min(MAX_ALIAS_COUNT),
            &extra,
        )
        .await?;
        findings.alias_accepted = accepted;
        findings.alias_count = count;
    }
    let get = get_query(&client, ctx, &url, &extra).await?;
    findings.get_query_enabled = has_data(&get.body_raw);
    findings.responded = get.error.is_none();
    emit(&findings);
    Ok(())
}

const DEFAULT_ENDPOINT: &str = "/graphql";
const DEFAULT_ALIAS_COUNT: usize = 50;
const MAX_ALIAS_COUNT: usize = 500;

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub url: String,
    #[arg(long, default_value = DEFAULT_ENDPOINT)]
    pub endpoint: String,
    #[arg(long)]
    pub introspection: bool,
    #[arg(long)]
    pub batching: bool,
    #[arg(long)]
    pub aliasing: bool,
    #[arg(long, default_value_t = DEFAULT_ALIAS_COUNT)]
    pub alias_count: usize,
    #[arg(long = "header", value_name = "K: V")]
    pub headers: Vec<String>,
}

const BATCH_MIN_RESULTS: usize = 2;

async fn introspect(
    client: &reqwest::Client,
    ctx: &Ctx,
    url: &str,
    extra: &[(String, String)],
) -> anyhow::Result<(bool, usize)> {
    let query = json!({"query": INTROSPECTION_QUERY});
    let spec = gql_request(ctx, url, "POST", &query.to_string(), extra)?;
    let out = http::send_once(client, &spec, http::NO_SNIPPET_LEN).await;
    let field_count = serde_json::from_slice::<serde_json::Value>(&out.body_raw)
        .ok()
        .and_then(|v| {
            v.pointer("/data/__schema/types")
                .and_then(|t| t.as_array())
                .map(|a| a.len())
        })
        .unwrap_or(0);
    Ok((field_count > 0, field_count))
}

async fn batch(
    client: &reqwest::Client,
    ctx: &Ctx,
    url: &str,
    extra: &[(String, String)],
) -> anyhow::Result<bool> {
    let batch = json!([
        {"query": "{ __typename }"},
        {"query": "{ __schema { types { name } } }"}
    ]);
    let spec = gql_request(ctx, url, "POST", &batch.to_string(), extra)?;
    let out = http::send_once(client, &spec, http::NO_SNIPPET_LEN).await;
    // Batching is enabled only if the server executed each batched operation:
    // a >=2-element array where every element carries non-null `data`. An array
    // of pure errors means the batch was received but rejected, not enabled.
    let executed = serde_json::from_slice::<serde_json::Value>(&out.body_raw)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .is_some_and(|a| a.len() >= BATCH_MIN_RESULTS && a.iter().all(value_has_data));
    Ok(executed)
}

async fn alias_bypass(
    client: &reqwest::Client,
    ctx: &Ctx,
    url: &str,
    count: usize,
    extra: &[(String, String)],
) -> anyhow::Result<(bool, usize)> {
    let aliases: Vec<String> = (0..count).map(|i| format!("a{i}: __typename")).collect();
    let query = format!("{{ {} }}", aliases.join(" "));
    let spec = gql_request(
        ctx,
        url,
        "POST",
        &json!({"query": query}).to_string(),
        extra,
    )?;
    let out = http::send_once(client, &spec, http::NO_SNIPPET_LEN).await;
    let accepted = has_data(&out.body_raw);
    Ok((accepted, if accepted { count } else { 0 }))
}

async fn get_query(
    client: &reqwest::Client,
    ctx: &Ctx,
    url: &str,
    extra: &[(String, String)],
) -> anyhow::Result<http::Outcome> {
    let encoded = "{__typename}".replace('{', "%7B").replace('}', "%7D");
    let get_url = format!("{url}?query={encoded}");
    let mut spec = cmd::base_spec(ctx, "GET", &get_url, &[], None)?;
    for (k, v) in extra {
        spec.headers
            .push(http::RequestHeader::Text(k.clone(), v.clone()));
    }
    Ok(http::send_once(client, &spec, http::NO_SNIPPET_LEN).await)
}

struct GqlFindings {
    pub introspection_enabled: bool,
    pub field_count: usize,
    pub batching_enabled: bool,
    pub alias_accepted: bool,
    pub alias_count: usize,
    pub get_query_enabled: bool,
    /// The GET probe, which always runs, got a response.
    pub responded: bool,
    pub issues: Vec<String>,
}

fn emit(f: &GqlFindings) {
    let mut issues = f.issues.clone();
    if f.introspection_enabled {
        issues.push("introspection-enabled".into());
    }
    if f.batching_enabled {
        issues.push("query-batching-enabled".into());
    }
    if f.alias_accepted {
        issues.push("alias-rate-limit-bypass-possible".into());
    }
    if f.get_query_enabled {
        issues.push("get-based-queries-enabled".into());
    }
    // Each enabled feature is an executed operation; the alias count alone does not
    // show a rate limit was bypassed.
    let executed = f.introspection_enabled || f.batching_enabled || f.get_query_enabled;
    let verdict = if executed {
        Verdict::new(PROVEN, "GRAPHQL MISCONFIGURATION")
    } else if f.alias_accepted {
        Verdict::new(
            LIKELY,
            "GRAPHQL MISCONFIGURATION: aliases accepted, rate limit not tested",
        )
    } else if f.responded {
        Verdict::new(COULD_NOT_REPRODUCE, "GRAPHQL SAFE")
    } else {
        Verdict::new(INCONCLUSIVE, "INCONCLUSIVE: no response from the endpoint")
    };
    super::emit(&serde_json::json!({
        "probe": "gql",
        "status": verdict.status,
        "verdict": verdict.text,
        "introspection_enabled": f.introspection_enabled,
        "introspection_field_count": f.field_count,
        "batching_enabled": f.batching_enabled,
        "alias_accepted": f.alias_accepted,
        "alias_count": f.alias_count,
        "get_query_enabled": f.get_query_enabled,
        "issues": issues,
    }));
}

// A GraphQL server returns 200 even for refused operations; the real signal is
// whether the response carries executed `data`, not the HTTP status.
fn has_data(body: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .is_some_and(|v| value_has_data(&v))
}

// One operation executed iff it carries a non-null `data` field.
fn value_has_data(v: &serde_json::Value) -> bool {
    v.get("data").is_some_and(|d| !d.is_null())
}

fn gql_request(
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

#[cfg(test)]
mod tests {
    #[test]
    fn introspection_query_is_valid_graphql() {
        assert!(super::INTROSPECTION_QUERY.contains("__schema"));
        assert!(super::INTROSPECTION_QUERY.starts_with("query"));
    }
}
