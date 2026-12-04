//! `krafter red-team race` — fire N identical requests at a barrier to expose TOCTOU /
//! missing-lock bugs such as double-spend, coupon reuse, or limit bypass.

use crate::cmd::ledger::row::{COULD_NOT_REPRODUCE, INCONCLUSIVE, LIKELY, Verdict};
use crate::config::Ctx;
use crate::http;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use tokio::sync::Barrier;

const RESPONSE_SNIPPET_LEN: usize = 120;

pub async fn run(a: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let spec = super::base_spec(ctx, &a.method, &a.url, &a.headers, a.body)?;
    let success_range = parse(&a.success)?;
    let preview = vec![format!("{} {} x{}", spec.method, spec.url, a.count)];
    if ctx.authorize_mutation("race", &preview)? {
        return Ok(());
    }
    let client = Arc::new(http::build_client(&ctx.http)?);
    let barrier = Arc::new(Barrier::new(a.count));
    eprintln!(
        "krafter: race: {} simultaneous {} {}",
        a.count, spec.method, spec.url
    );

    let mut handles = Vec::with_capacity(a.count);
    for _ in 0..a.count {
        let client = client.clone();
        let barrier = barrier.clone();
        let spec = spec.clone();
        handles.push(tokio::spawn(async move {
            barrier.wait().await;
            http::send_once(&client, &spec, RESPONSE_SNIPPET_LEN).await
        }));
    }

    let mut by_status: BTreeMap<u16, usize> = BTreeMap::new();
    let mut successes = 0usize;
    // A request that never completed is not a denial and not an effect: counting
    // it as either turns a dropped connection into a verdict.
    let mut errors = 0usize;
    // Negative control: distinct response bodies among successes = distinct real
    // effects. A locked/idempotent endpoint yields one; a double-spend many.
    let mut effects: BTreeSet<String> = BTreeSet::new();
    let mut latencies = Vec::with_capacity(a.count);
    for h in handles {
        if let Ok(o) = h.await {
            if o.error.is_some() {
                errors += 1;
                continue;
            }
            *by_status.entry(o.status).or_default() += 1;
            latencies.push(o.latency_ms);
            if success_range.contains(o.status) {
                successes += 1;
                effects.insert(o.body_sha8);
            }
        }
    }

    emit(RaceRun {
        url: &spec.url,
        success_range: &a.success,
        fired: a.count,
        successes,
        distinct_successes: effects.len(),
        errors,
        by_status,
        latencies: &latencies,
    });
    Ok(())
}

const DEFAULT_REQUEST_COUNT: usize = 20;
const DEFAULT_METHOD: &str = "POST";
const DEFAULT_SUCCESS_RANGE: &str = "200-299";

#[derive(clap::Args)]
pub struct Args {
    /// URL or path to hammer.
    #[arg(long)]
    url: String,
    #[arg(long, default_value = DEFAULT_METHOD)]
    method: String,
    #[arg(long = "header", value_name = "K: V")]
    headers: Vec<String>,
    #[arg(long)]
    body: Option<String>,
    /// Number of simultaneous requests.
    #[arg(long, default_value_t = DEFAULT_REQUEST_COUNT)]
    count: usize,
    /// Status range counted as "success", e.g. "200-299".
    #[arg(long, default_value = DEFAULT_SUCCESS_RANGE)]
    success: String,
}

struct StatusRange {
    lo: u16,
    hi: u16,
}

impl StatusRange {
    fn contains(&self, status: u16) -> bool {
        (self.lo..=self.hi).contains(&status)
    }
}

fn parse(s: &str) -> anyhow::Result<StatusRange> {
    let (lo, hi) = s
        .split_once('-')
        .ok_or_else(|| anyhow::anyhow!("range must be 'lo-hi'"))?;
    Ok(StatusRange {
        lo: lo.trim().parse()?,
        hi: hi.trim().parse()?,
    })
}

// A race needs MORE THAN ONE distinct successful effect; one effect = idempotent.
const DISTINCT_EFFECT_THRESHOLD: usize = 1;
const NO_ERRORS: usize = 0;

struct RaceRun<'a> {
    pub url: &'a str,
    pub success_range: &'a str,
    pub fired: usize,
    pub successes: usize,
    pub distinct_successes: usize,
    pub errors: usize,
    pub by_status: BTreeMap<u16, usize>,
    pub latencies: &'a [u64],
}

fn emit(v: RaceRun) {
    let verdict = verdict(v.fired, v.successes, v.distinct_successes, v.errors);
    super::emit(&json!({
        "tool": "race",
        "url": v.url,
        "fired": v.fired,
        "success_range": v.success_range,
        "successes": v.successes,
        "distinct_successes": v.distinct_successes,
        "errors": v.errors,
        "by_status": v.by_status.into_iter().map(|(k, c)| (k.to_string(), c)).collect::<BTreeMap<_, _>>(),
        "latency": crate::util::stats(v.latencies),
        "status": verdict.status,
        "verdict": verdict.text,
    }));
}

/// Distinct effects show the endpoint is not idempotent; whether only one should
/// succeed is a business rule the probe cannot see, so it is LIKELY, not PROVEN.
fn verdict(fired: usize, successes: usize, distinct: usize, errors: usize) -> Verdict {
    // A dropped request can hide an effect; it cannot invent one. Observed
    // distinct effects are proof on their own, everything else needs a full run.
    if distinct > DISTINCT_EFFECT_THRESHOLD {
        let caveat = if errors > NO_ERRORS {
            format!(" ({errors} of {fired} requests never completed)")
        } else {
            String::new()
        };
        return Verdict::new(
            LIKELY,
            format!(
                "POSSIBLE RACE - {successes} succeeded with {distinct} DISTINCT effects; if only one should, this is a TOCTOU/missing-lock bug{caveat}"
            ),
        );
    }
    if errors > NO_ERRORS {
        return Verdict::new(
            INCONCLUSIVE,
            format!(
                "INCONCLUSIVE - {errors} of {fired} requests never completed, so a locked endpoint and a dropped connection look the same; rerun or lower --count"
            ),
        );
    }
    Verdict::new(
        COULD_NOT_REPRODUCE,
        format!(
            "no race observed ({successes} succeeded, {distinct} distinct effect); endpoint looks idempotent/locked"
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::verdict;

    const FIRED: usize = 20;

    #[test]
    fn a_dropped_run_cannot_claim_a_locked_endpoint() {
        // 15 of 20 never completed: "no race" would be indistinguishable from
        // "the requests that would have raced never arrived".
        let v = verdict(FIRED, 5, 1, 15).text;
        assert!(v.starts_with("INCONCLUSIVE"), "{v}");
    }

    #[test]
    fn observed_effects_stand_even_when_some_requests_dropped() {
        // A dropped request can hide an effect, never create one.
        let v = verdict(FIRED, 5, 5, 15).text;
        assert!(v.starts_with("POSSIBLE RACE"), "{v}");
        assert!(v.contains("never completed"), "{v}");
    }

    #[test]
    fn one_distinct_effect_is_not_a_race() {
        let v = verdict(FIRED, 1, 1, 0).text;
        assert!(v.starts_with("no race observed"), "{v}");
    }

    #[test]
    fn distinct_effects_are_a_race() {
        let v = verdict(FIRED, 6, 6, 0).text;
        assert!(v.starts_with("POSSIBLE RACE"), "{v}");
    }
}
