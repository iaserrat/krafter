//! `krafter red-team redirect` — open redirect: does the target send the client
//! to a host the attacker chose? Baseline-subtracted, redirects not followed.

use crate::cmd::ledger::row::{COULD_NOT_REPRODUCE, INCONCLUSIVE, PROVEN, Verdict};
use crate::config::Ctx;
use crate::{cmd, http};
use serde_json::json;
use std::path::PathBuf;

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
        if let Some(evidence) = proves(&outcome, &baseline) {
            findings.push(json!({
                "payload": payload, "status": outcome.status,
                "location": outcome.location, "evidence": evidence,
            }));
        }
    }
    let verdict = if !findings.is_empty() {
        Verdict::new(PROVEN, "OPEN REDIRECT")
    } else if baseline.error.is_some() {
        Verdict::new(
            INCONCLUSIVE,
            "INCONCLUSIVE: no response to the baseline request",
        )
    } else {
        Verdict::new(COULD_NOT_REPRODUCE, "NO OPEN REDIRECT")
    };
    cmd::emit(&json!({
        "tool": "redirect", "url_template": spec.url, "status": verdict.status, "verdict": verdict.text,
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

#[derive(clap::Args)]
pub struct Args {
    /// URL or path containing `{FUZZ}` where the redirect target goes.
    #[arg(long)]
    pub url: String,
    /// Comma-separated payload override (default: a built-in set).
    #[arg(long)]
    pub payloads: Option<String>,
    /// Read payloads from a file, one per line.
    #[arg(long)]
    pub wordlist: Option<PathBuf>,
    #[arg(long = "header", value_name = "K: V")]
    pub headers: Vec<String>,
}

// What counts as proof for this probe, and what the baseline rules out.

/// Proof: the Location header points at the canary host, and the baseline
/// redirect does not. A 3xx to a relative path proves nothing.
fn proves(outcome: &http::Outcome, baseline: &http::Outcome) -> Option<String> {
    let location = outcome.location.as_deref()?;
    if !location.contains(CANARY_HOST) || !location.contains(CANARY_PATH) {
        return None;
    }
    if baseline
        .location
        .as_deref()
        .is_some_and(|b| b.contains(CANARY_HOST))
    {
        return None;
    }
    Some(format!("Location: {location}"))
}

#[cfg(test)]
mod tests {
    use super::proves;
    use crate::http;

    fn outcome(status: u16, location: Option<&str>) -> http::Outcome {
        http::Outcome {
            status,
            location: location.map(str::to_string),
            ..Default::default()
        }
    }

    #[test]
    fn only_a_canary_host_in_location_proves_it() {
        let base = outcome(302, Some("/home"));
        assert!(
            proves(
                &outcome(302, Some("https://evil.example/rtk-redirect")),
                &base
            )
            .is_some()
        );
        assert!(proves(&outcome(302, Some("//evil.example/rtk-redirect")), &base).is_some());
        // A redirect to a relative path is not an open redirect.
        assert!(proves(&outcome(302, Some("/dashboard")), &base).is_none());
        // A 200 with a body is not a redirect.
        assert!(proves(&outcome(200, None), &base).is_none());
        // A baseline that already redirects to the canary is not our finding.
        let canary_base = outcome(302, Some("https://evil.example/rtk-redirect"));
        assert!(
            proves(
                &outcome(302, Some("https://evil.example/rtk-redirect")),
                &canary_base
            )
            .is_none()
        );
    }
}
