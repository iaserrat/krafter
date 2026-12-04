//! `krafter red-team timing` — measure response-latency differences between two inputs.
//! Interleaves variants to cancel drift and reports distributions.

use crate::cmd::ledger::row::{COULD_NOT_REPRODUCE, LIKELY};
use crate::config::Ctx;
use crate::http;
use crate::util::Stats;
use serde_json::json;

pub async fn run(a: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let spec = super::base_spec(ctx, &a.method, &a.url, &a.headers, a.body)?;
    let client = http::build_client(&ctx.http)?;
    eprintln!(
        "krafter: timing: {} samples/variant, interleaved",
        a.samples
    );

    let spec_a = spec.render("VAR", &a.a_value);
    let spec_b = spec.render("VAR", &a.b_value);
    let (mut la, mut lb) = (Vec::new(), Vec::new());

    let _ = http::send_once(&client, &spec_a, http::NO_SNIPPET_LEN).await;
    for _ in 0..a.samples {
        sample(&client, &spec_a, &mut la).await;
        sample(&client, &spec_b, &mut lb).await;
    }

    let (Some(sa), Some(sb)) = (crate::util::stats(&la), crate::util::stats(&lb)) else {
        anyhow::bail!("no clean latency samples (target erroring? use --samples > 0)");
    };
    emit(&spec.url, &a.a_value, &a.b_value, sa, sb);
    Ok(())
}

// Record microsecond latency, dropping transport/error responses so failures
// can't inject 0us or noise into the distribution.
async fn sample(client: &reqwest::Client, spec: &http::RequestSpec, into: &mut Vec<u64>) {
    let out = http::send_once(client, spec, http::NO_SNIPPET_LEN).await;
    if out.error.is_some() {
        eprintln!(
            "krafter: warning: timing: dropped errored sample: {:?}",
            out.error
        );
        return;
    }
    into.push(out.latency_us);
}

const DEFAULT_SAMPLES: usize = 30;
const DEFAULT_METHOD: &str = "POST";

#[derive(clap::Args)]
pub struct Args {
    /// URL or path containing the `{VAR}` placeholder.
    #[arg(long)]
    url: String,
    #[arg(long, default_value = DEFAULT_METHOD)]
    method: String,
    #[arg(long = "header", value_name = "K: V")]
    headers: Vec<String>,
    /// Body template containing `{VAR}`.
    #[arg(long)]
    body: Option<String>,
    /// Value A (e.g. a valid username).
    #[arg(long)]
    a_value: String,
    /// Value B (e.g. an invalid username).
    #[arg(long)]
    b_value: String,
    /// Samples per variant.
    #[arg(long, default_value_t = DEFAULT_SAMPLES)]
    samples: usize,
}

const ROUND_2_SCALE: f64 = 100.0;

// Samples are microseconds (sub-ms side-channels truncate to 0 in ms); the Stats
// `_ms` fields therefore carry microsecond values here.
fn emit(url_template: &str, a_value: &str, b_value: &str, a: Stats, b: Stats) {
    let median_delta = a.median_ms - b.median_ms;
    let signal = detect(median_delta, variant(&a), variant(&b));
    super::emit(&json!({
        "tool": "timing",
        "url_template": url_template,
        "a_value": a_value,
        "b_value": b_value,
        "units": "microseconds",
        "a": a,
        "b": b,
        "median_delta_us": round2(median_delta),
        "signal": signal,
        // A statistical difference is a lead: LIKELY, never PROVEN.
        "status": if signal { LIKELY } else { COULD_NOT_REPRODUCE },
        "note": note(signal),
    }));
}

fn variant(s: &Stats) -> Variant {
    Variant {
        stddev: s.stddev_ms,
        count: s.count,
    }
}

fn note(signal: bool) -> &'static str {
    if signal {
        "median delta exceeds 3 combined standard errors of the median - a timing side-channel is plausible; raise --samples to tighten"
    } else {
        "no significant timing signal at this sample size"
    }
}

fn round2(x: f64) -> f64 {
    (x * ROUND_2_SCALE).round() / ROUND_2_SCALE
}

// Two-sample timing decision. Compares the median delta against the combined
// standard error of the two medians, so the threshold tightens as samples grow
// (unlike a fixed k*stddev rule). Units are whatever the samples carry (us).

// Asymptotic SE of the median is sqrt(pi/2) * stddev / sqrt(n) for large n.
const MEDIAN_SE_FACTOR: f64 = 1.2533;
// Three-sigma two-sided confidence: delta must clear 3 combined standard errors.
const Z_THRESHOLD: f64 = 3.0;
const ZERO: f64 = 0.0;
const NO_SAMPLES: usize = 0;

struct Variant {
    pub stddev: f64,
    pub count: usize,
}

fn detect(median_delta: f64, a: Variant, b: Variant) -> bool {
    let combined_se = (median_se(&a).powi(2) + median_se(&b).powi(2)).sqrt();
    if combined_se == ZERO {
        // Zero variance in both samples: any nonzero, reproducible delta is real.
        return median_delta != ZERO;
    }
    median_delta.abs() > Z_THRESHOLD * combined_se
}

fn median_se(v: &Variant) -> f64 {
    if v.count == NO_SAMPLES {
        return ZERO;
    }
    MEDIAN_SE_FACTOR * v.stddev / (v.count as f64).sqrt()
}

#[cfg(test)]
mod tests {
    use super::{Variant, detect};

    fn v(stddev: f64, count: usize) -> Variant {
        Variant { stddev, count }
    }

    // Constant-time: zero delta with real noise must NOT flag (false-positive guard).
    #[test]
    fn no_delta_with_noise_clears() {
        assert!(!detect(0.0, v(50.0, 60), v(50.0, 60)));
    }

    // A sub-ms delta (~400us) that clears 3 combined SEs at n=60 must flag.
    #[test]
    fn submillisecond_delta_over_noise_flags() {
        assert!(detect(400.0, v(50.0, 60), v(50.0, 60)));
    }

    // Edge case the old rule failed: identical samples (stddev=0) with a real delta.
    #[test]
    fn zero_variance_nonzero_delta_flags() {
        assert!(detect(120.0, v(0.0, 30), v(0.0, 30)));
    }

    // Zero variance AND zero delta is not a signal.
    #[test]
    fn zero_variance_zero_delta_clears() {
        assert!(!detect(0.0, v(0.0, 30), v(0.0, 30)));
    }

    // More samples tighten the threshold: a delta inside noise at n=10 clears, but
    // the same delta with the same per-sample noise crosses the bar at n=400.
    #[test]
    fn threshold_tightens_with_sample_count() {
        assert!(!detect(60.0, v(120.0, 10), v(120.0, 10)));
        assert!(detect(60.0, v(120.0, 400), v(120.0, 400)));
    }
}
