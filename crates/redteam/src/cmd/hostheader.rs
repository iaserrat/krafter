//! `krafter red-team hostheader` — host header injection: is the attacker's host
//! reflected into the response or a redirect? That is password-reset poisoning
//! and cache poisoning in one probe.

use crate::config::Ctx;
use crate::{cmd, http};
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
        if let Some(where_) = proves(&outcome, &baseline) {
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

#[derive(clap::Args)]
pub struct Args {
    /// URL or path to request.
    #[arg(long)]
    pub url: String,
    #[arg(long = "header", value_name = "K: V")]
    pub headers: Vec<String>,
}

// What counts as proof for this probe, and what the baseline rules out.

/// Proof: the canary host is echoed into the body or into a redirect, and the
/// ordinary request does not contain it.
fn proves(outcome: &http::Outcome, baseline: &http::Outcome) -> Option<&'static str> {
    let in_location = outcome
        .location
        .as_deref()
        .is_some_and(|l| l.contains(CANARY_HOST));
    let in_body = outcome
        .body_raw
        .windows(CANARY_HOST.len())
        .any(|w| w == CANARY_HOST.as_bytes());
    let base_has = baseline
        .body_raw
        .windows(CANARY_HOST.len())
        .any(|w| w == CANARY_HOST.as_bytes())
        || baseline
            .location
            .as_deref()
            .is_some_and(|l| l.contains(CANARY_HOST));
    if base_has {
        return None;
    }
    match (in_location, in_body) {
        (true, _) => Some("location"),
        (_, true) => Some("body"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::proves;
    use crate::http;

    fn outcome(status: u16, body: &str, location: Option<&str>) -> http::Outcome {
        http::Outcome {
            status,
            body_len: body.len(),
            body_raw: body.as_bytes().to_vec(),
            location: location.map(str::to_string),
            ..Default::default()
        }
    }

    #[test]
    fn a_reflected_canary_proves_it() {
        let base = outcome(200, "welcome", None);
        assert_eq!(
            proves(&outcome(200, "reset: https://evil.example/x", None), &base),
            Some("body")
        );
        assert_eq!(
            proves(&outcome(302, "", Some("https://evil.example/x")), &base),
            Some("location")
        );
        // The baseline already mentions the canary: not attributable.
        let canary_base = outcome(200, "hello evil.example", None);
        assert!(proves(&outcome(200, "hello evil.example", None), &canary_base).is_none());
        assert!(proves(&outcome(200, "welcome", None), &base).is_none());
    }
}
