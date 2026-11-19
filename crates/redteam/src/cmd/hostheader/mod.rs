//! `krafter red-team hostheader` — host header injection: is the attacker's host
//! reflected into the response or a redirect? That is password-reset poisoning
//! and cache poisoning in one probe.

mod args;
mod prove;

#[cfg(test)]
mod tests;

pub use args::Args;

use crate::{cmd, config::Ctx, http};
use serde_json::json;

const CANARY_HOST: &str = "evil.example";
const HEADERS: &[(&str, &str)] = &[
    ("Host", CANARY_HOST),
    ("X-Forwarded-Host", CANARY_HOST),
    ("X-Forwarded-Server", CANARY_HOST),
    ("X-Host", CANARY_HOST),
    ("X-Original-Host", CANARY_HOST),
];
const SNIPPET: usize = 0;

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let client = http::build_client(&ctx.http)?;
    let spec = cmd::base_spec(ctx, "GET", &args.url, &args.headers, None)?;
    let baseline = http::send_once(&client, &spec, SNIPPET).await;
    eprintln!(
        "krafter: hostheader: {} header(s) into {}",
        HEADERS.len(),
        spec.url
    );
    let mut findings = Vec::new();
    for (name, value) in HEADERS {
        let mut probe = spec.clone();
        probe.headers.push(http::RequestHeader::Text(
            (*name).to_string(),
            (*value).to_string(),
        ));
        let outcome = http::send_once(&client, &probe, SNIPPET).await;
        if let Some(where_) = prove::proves(&outcome, &baseline) {
            findings.push(json!({
                "header": name, "status": outcome.status,
                "location": outcome.location, "reflected_in": where_,
            }));
        }
    }
    let verdict = if findings.is_empty() {
        "NO HOST HEADER INJECTION"
    } else {
        "HOST HEADER INJECTION"
    };
    cmd::emit(&json!({
        "tool": "hostheader", "url": spec.url, "verdict": verdict,
        "canary": CANARY_HOST, "tested": HEADERS.len(),
        "baseline": {"status": baseline.status},
        "findings": findings,
    }));
    Ok(())
}
