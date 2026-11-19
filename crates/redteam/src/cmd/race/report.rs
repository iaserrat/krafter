use serde_json::json;
use std::collections::BTreeMap;

// A race needs MORE THAN ONE distinct successful effect; one effect = idempotent.
const DISTINCT_EFFECT_THRESHOLD: usize = 1;
const NO_ERRORS: usize = 0;

pub(super) struct Verdict<'a> {
    pub url: &'a str,
    pub success_range: &'a str,
    pub fired: usize,
    pub successes: usize,
    pub distinct_successes: usize,
    pub errors: usize,
    pub by_status: BTreeMap<u16, usize>,
    pub latencies: &'a [u64],
}

pub(super) fn emit(v: Verdict) {
    let verdict = verdict(v.fired, v.successes, v.distinct_successes, v.errors);
    super::super::emit(&json!({
        "tool": "race",
        "url": v.url,
        "fired": v.fired,
        "success_range": v.success_range,
        "successes": v.successes,
        "distinct_successes": v.distinct_successes,
        "errors": v.errors,
        "by_status": v.by_status.into_iter().map(|(k, c)| (k.to_string(), c)).collect::<BTreeMap<_, _>>(),
        "latency": crate::util::stats(v.latencies),
        "verdict": verdict,
    }));
}

pub(super) fn verdict(fired: usize, successes: usize, distinct: usize, errors: usize) -> String {
    // A dropped request can hide an effect; it cannot invent one. Observed
    // distinct effects are proof on their own, everything else needs a full run.
    if distinct > DISTINCT_EFFECT_THRESHOLD {
        let caveat = if errors > NO_ERRORS {
            format!(" ({errors} of {fired} requests never completed)")
        } else {
            String::new()
        };
        return format!(
            "POSSIBLE RACE - {successes} succeeded with {distinct} DISTINCT effects; if only one should, this is a TOCTOU/missing-lock bug{caveat}"
        );
    }
    if errors > NO_ERRORS {
        return format!(
            "INCONCLUSIVE - {errors} of {fired} requests never completed, so a locked endpoint and a dropped connection look the same; rerun or lower --count"
        );
    }
    format!(
        "no race observed ({successes} succeeded, {distinct} distinct effect); endpoint looks idempotent/locked"
    )
}
