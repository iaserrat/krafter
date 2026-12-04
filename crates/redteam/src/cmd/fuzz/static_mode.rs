use super::Args;
use super::payloads;
use crate::cmd::ledger::row::{COULD_NOT_REPRODUCE, INCONCLUSIVE, LIKELY, PROVEN, Verdict};
use crate::config::Ctx;
use crate::{cmd, http};
use futures::{StreamExt, stream};
use serde_json::json;

const BASELINE: &str = "rtkbaselinecanary";
const SNIPPET_LEN: usize = 240;
const DEFAULT_CONCURRENCY: usize = 1;

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let spec = cmd::base_spec(
        ctx,
        &args.method,
        &args.url,
        &args.headers,
        args.body.clone(),
    )?;
    let payloads = payloads::load_payloads(&args)?;
    if payloads.is_empty() {
        anyhow::bail!("no payloads — pass --wordlist or --payloads <set>");
    }
    let client = http::build_client(&ctx.http)?;
    let base = http::send_once(
        &client,
        &spec.render("FUZZ", BASELINE),
        http::NO_SNIPPET_LEN,
    )
    .await;
    eprintln!(
        "krafter: fuzz: baseline probe, then {} payloads",
        payloads.len()
    );
    let mut findings = run_payloads(&args, &payloads, &client, &spec, &base).await;
    findings.sort_by_key(|f| !f["interesting"].as_bool().unwrap_or(false));
    emit(spec.url, &payloads, &base, findings);
    Ok(())
}

async fn run_payloads(
    args: &Args,
    payloads: &[String],
    client: &reqwest::Client,
    spec: &http::RequestSpec,
    base: &http::Outcome,
) -> Vec<serde_json::Value> {
    stream::iter(payloads.iter().cloned())
        .map(|payload| {
            classify_payload(
                args,
                client.clone(),
                spec.render("FUZZ", &payload),
                base.clone(),
                payload,
            )
        })
        .buffer_unordered(args.concurrency.unwrap_or(DEFAULT_CONCURRENCY))
        .collect()
        .await
}

pub(super) fn snippet_len() -> usize {
    SNIPPET_LEN
}

const LATENCY_MULTIPLIER: u64 = 3;
const LATENCY_FLOOR_MS: u64 = 750;

async fn classify_payload(
    args: &Args,
    client: reqwest::Client,
    spec: http::RequestSpec,
    base: http::Outcome,
    payload: String,
) -> serde_json::Value {
    let outcome = http::send_once(&client, &spec, snippet_len()).await;
    let reasons = reasons(args, &payload, &outcome, &base);
    let matched = args
        .match_substr
        .as_ref()
        .is_some_and(|m| matches(&payload, &outcome, &base, m.as_bytes()));
    json!({
        "payload": payload, "status": outcome.status, "body_len": outcome.body_len,
        "latency_ms": outcome.latency_ms, "interesting": !reasons.is_empty(),
        "matched": matched, "reasons": reasons, "snippet": outcome.snippet,
    })
}

fn reasons(
    args: &Args,
    payload: &str,
    outcome: &http::Outcome,
    base: &http::Outcome,
) -> Vec<String> {
    let mut out = Vec::new();
    if outcome.error.is_none() && outcome.status != base.status {
        out.push(format!(
            "status {} != baseline {}",
            outcome.status, base.status
        ));
    }
    if (outcome.body_len as i64 - base.body_len as i64).unsigned_abs() as usize > args.len_threshold
    {
        out.push(format!(
            "len {} vs baseline {}",
            outcome.body_len, base.body_len
        ));
    }
    if outcome.latency_ms > base.latency_ms.saturating_mul(LATENCY_MULTIPLIER) + LATENCY_FLOOR_MS {
        out.push(format!(
            "latency {}ms vs baseline {}ms",
            outcome.latency_ms, base.latency_ms
        ));
    }
    if reflected(payload, outcome, base) {
        out.push("payload reflected in response".into());
    }
    if let Some(m) = args.match_substr.as_ref()
        && matches(payload, outcome, base, m.as_bytes())
    {
        out.push(format!("matched '{m}'"));
    }
    if let Some(error) = &outcome.error {
        out.push(format!("transport error: {error}"));
    }
    out
}

// Baseline subtraction over full body: reflected = present in the response AND
// absent from the baseline body, so a constant body is not a false positive.
// A payload with no HTML metacharacter proves nothing about encoding: an echoed
// `javascript:alert(1)` is inert text whether or not the sink escapes.
fn reflected(payload: &str, outcome: &http::Outcome, base: &http::Outcome) -> bool {
    let needle = payload.as_bytes();
    cmd::cov::proves_unescaped(needle)
        && contains(&outcome.body_raw, needle)
        && !contains(&base.body_raw, needle)
}

/// The marker is in the response body, absent from the baseline's and from the payload:
/// a page that already carries it, or merely echoes the payload, proves nothing.
fn matches(payload: &str, outcome: &http::Outcome, base: &http::Outcome, needle: &[u8]) -> bool {
    outcome.error.is_none()
        && !contains(payload.as_bytes(), needle)
        && contains(&outcome.body_raw, needle)
        && !contains(&base.body_raw, needle)
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    needle.len() <= haystack.len() && haystack.windows(needle.len()).any(|w| w == needle)
}

fn emit(url: String, payloads: &[String], base: &http::Outcome, findings: Vec<serde_json::Value>) {
    let count = |key: &str| {
        findings
            .iter()
            .filter(|f| f[key].as_bool().unwrap_or(false))
            .count()
    };
    let interesting = count("interesting");
    let matched = count("matched");
    let verdict = if matched > 0 {
        Verdict::new(
            PROVEN,
            format!("MATCHED: {matched} payload(s) produced the marker the baseline lacks"),
        )
    } else if base.error.is_some() {
        Verdict::new(
            INCONCLUSIVE,
            "INCONCLUSIVE: no response to the baseline request",
        )
    } else if interesting > 0 {
        Verdict::new(
            LIKELY,
            "INTERESTING INPUT HANDLING: status, length, latency or reflection differs from baseline",
        )
    } else {
        Verdict::new(COULD_NOT_REPRODUCE, "no anomalies from these payloads")
    };
    cmd::emit(&json!({
        "tool": "fuzz",
        "mode": "static",
        "status": verdict.status,
        "verdict": verdict.text,
        "url_template": url,
        "baseline": {"status": base.status, "body_len": base.body_len, "latency_ms": base.latency_ms},
        "tested": payloads.len(),
        "interesting_count": interesting,
        "results": findings,
    }));
}
