//! `krafter red-team redirect` — open redirect: does the target send the client
//! to a host the attacker chose? Baseline-subtracted, redirects not followed.

mod args;
mod prove;

#[cfg(test)]
mod tests;

pub use args::Args;

use crate::{cmd, config::Ctx, http};
use serde_json::json;

/// `.example` is reserved: it can never resolve to a real site.
const CANARY_HOST: &str = "evil.example";
const CANARY_PATH: &str = "/rtk-redirect";
const DEFAULT_PAYLOADS: &[&str] = &[
    "https://evil.example/rtk-redirect",
    "//evil.example/rtk-redirect",
    "https://evil.example@127.0.0.1/rtk-redirect",
    "///evil.example/rtk-redirect",
    "/\\evil.example/rtk-redirect",
];
const BASELINE_VALUE: &str = "/rtk-baseline";
const SNIPPET: usize = 0;

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let client = http::build_client(&ctx.http)?;
    let payloads =
        crate::cmd::payloads::load(&args.payloads, args.wordlist.as_deref(), DEFAULT_PAYLOADS)?;
    let spec = cmd::base_spec(ctx, "GET", &args.url, &args.headers, None)?;
    let baseline = http::send_once(&client, &spec.render("FUZZ", BASELINE_VALUE), SNIPPET).await;
    eprintln!(
        "krafter: redirect: {} payload(s) into {} (baseline {})",
        payloads.len(),
        spec.url,
        baseline.status
    );
    let mut findings = Vec::new();
    for payload in payloads {
        let outcome = http::send_once(&client, &spec.render("FUZZ", &payload), SNIPPET).await;
        if let Some(evidence) = prove::proves(&outcome, &baseline) {
            findings.push(json!({
                "payload": payload, "status": outcome.status,
                "location": outcome.location, "evidence": evidence,
            }));
        }
    }
    let verdict = if findings.is_empty() {
        "NO OPEN REDIRECT"
    } else {
        "OPEN REDIRECT"
    };
    cmd::emit(&json!({
        "tool": "redirect", "url_template": spec.url, "verdict": verdict,
        "canary": CANARY_HOST, "tested": payloads_len(&args, DEFAULT_PAYLOADS),
        "baseline": {"status": baseline.status, "location": baseline.location},
        "findings": findings,
    }));
    Ok(())
}

fn payloads_len(args: &Args, default: &[&str]) -> usize {
    args.payloads
        .as_deref()
        .map(|p| p.split(',').filter(|s| !s.trim().is_empty()).count())
        .unwrap_or(default.len())
}
