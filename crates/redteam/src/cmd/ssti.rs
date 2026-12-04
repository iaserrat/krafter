//! `krafter red-team ssti` — template injection: does the server evaluate what it
//! was given? Proof is the arithmetic result, which an echo cannot produce.

use crate::config::Ctx;
use crate::{cmd, http};
use serde_json::json;
use std::path::PathBuf;

/// A product unlikely to appear by accident (4011), in the syntax of each engine.
/// Characters of a response body kept as evidence.
const SNIPPET_CHARS: usize = 120;
const EXPR: &str = "1337*3";
const RESULT: &str = "4011";
const DEFAULT_PAYLOADS: &[&str] = &["{{1337*3}}", "${1337*3}", "<%= 1337*3 %>", "#{1337*3}"];
const BASELINE_VALUE: &str = "rtk-baseline-text";
const SNIPPET: usize = 400;

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let client = http::build_client(&ctx.http)?;
    let payloads =
        crate::cmd::payloads::load(&args.payloads, args.wordlist.as_deref(), DEFAULT_PAYLOADS)?;
    let spec = cmd::base_spec(ctx, "GET", &args.url, &args.headers, None)?;
    let baseline = http::send_once(&client, &spec.render("FUZZ", BASELINE_VALUE), SNIPPET).await;
    eprintln!(
        "krafter: ssti: {} payload(s) into {} (expecting {RESULT})",
        payloads.len(),
        spec.url
    );
    let mut findings = Vec::new();
    for payload in &payloads {
        let outcome = http::send_once(&client, &spec.render("FUZZ", payload), SNIPPET).await;
        if proves(&outcome, &baseline) {
            findings.push(json!({
                "payload": payload, "status": outcome.status, "result": RESULT,
                "snippet": text(&outcome.body_raw),
            }));
        }
    }
    let verdict = if findings.is_empty() {
        "NO TEMPLATE INJECTION"
    } else {
        "TEMPLATE INJECTION"
    };
    cmd::emit(&json!({
        "tool": "ssti", "url_template": spec.url, "verdict": verdict,
        "expression": EXPR, "expected": RESULT, "tested": payloads.len(),
        "baseline": {"status": baseline.status, "body_len": baseline.body_len},
        "findings": findings,
    }));
    Ok(())
}

/// Proof: the evaluated product appears, and the baseline does not contain it.
/// An echoed payload contains `1337*3`, never `4011`.
fn proves(outcome: &http::Outcome, baseline: &http::Outcome) -> bool {
    if !http::is_success(outcome.status) || outcome.error.is_some() {
        return false;
    }
    let in_body = contains(&outcome.body_raw, RESULT.as_bytes());
    let in_base = contains(&baseline.body_raw, RESULT.as_bytes());
    in_body && !in_base
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn text(body: &[u8]) -> String {
    String::from_utf8_lossy(body)
        .chars()
        .take(SNIPPET_CHARS)
        .collect()
}

#[derive(clap::Args)]
pub struct Args {
    /// URL or path containing `{FUZZ}` where the template goes.
    #[arg(long)]
    pub url: String,
    #[arg(long)]
    pub payloads: Option<String>,
    #[arg(long)]
    pub wordlist: Option<PathBuf>,
    #[arg(long = "header", value_name = "K: V")]
    pub headers: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(status: u16, text: &str) -> http::Outcome {
        http::Outcome {
            status,
            body_len: text.len(),
            body_raw: text.as_bytes().to_vec(),
            ..Default::default()
        }
    }

    #[test]
    fn the_evaluated_product_proves_it_and_an_echo_does_not() {
        let base = body(200, "<p>hello rtk-baseline-text</p>");
        assert!(proves(&body(200, "<p>hello 4011</p>"), &base));
        // An echoing server returns the payload, never the product.
        assert!(!proves(&body(200, "<p>hello {{1337*3}}</p>"), &base));
        // A body that already contains 4011 is not evidence.
        assert!(!proves(&body(200, "4011"), &body(200, "4011")));
        assert!(!proves(&body(500, "4011"), &base));
    }
}
