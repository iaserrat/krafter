//! `krafter red-team timing` — measure response-latency differences between two inputs.
//! Samples A/B pairs back to back and decides on the pairs: load slows both halves
//! of a pair alike, so it does not hide a real difference.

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
    for i in 0..a.samples {
        // Alternate which half goes first so a first-request cost cancels out.
        let first_a = i % 2 == 0;
        let (first, second) = if first_a {
            (&spec_a, &spec_b)
        } else {
            (&spec_b, &spec_a)
        };
        let (Some(x), Some(y)) = (sample(&client, first).await, sample(&client, second).await)
        else {
            continue;
        };
        la.push(if first_a { x } else { y });
        lb.push(if first_a { y } else { x });
    }

    let (Some(sa), Some(sb)) = (crate::util::stats(&la), crate::util::stats(&lb)) else {
        anyhow::bail!("no clean latency samples (target erroring? use --samples > 0)");
    };
    emit(&spec.url, &a.a_value, &a.b_value, sa, sb, signs(&la, &lb));
    Ok(())
}

// Microsecond latency, or None for a transport error: a pair with an errored
// half is dropped whole so failures can't inject 0us into the comparison.
async fn sample(client: &reqwest::Client, spec: &http::RequestSpec) -> Option<u64> {
    let out = http::send_once(client, spec, http::NO_SNIPPET_LEN).await;
    if out.error.is_some() {
        eprintln!(
            "krafter: warning: timing: dropped errored pair: {:?}",
            out.error
        );
        return None;
    }
    Some(out.latency_us)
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
fn emit(url_template: &str, a_value: &str, b_value: &str, a: Stats, b: Stats, pairs: Signs) {
    let median_delta = a.median_ms - b.median_ms;
    let signal = detect(&pairs);
    super::emit(&json!({
        "tool": "timing",
        "url_template": url_template,
        "a_value": a_value,
        "b_value": b_value,
        "units": "microseconds",
        "a": a,
        "b": b,
        "median_delta_us": round2(median_delta),
        "pairs": {"a_slower": pairs.a_slower, "b_slower": pairs.b_slower},
        "signal": signal,
        // A statistical difference is a lead: LIKELY, never PROVEN.
        "status": if signal { LIKELY } else { COULD_NOT_REPRODUCE },
        "note": note(signal),
    }));
}

fn note(signal: bool) -> &'static str {
    if signal {
        "one input was slower in more pairs than chance allows (sign test, 3 sigma) - a timing side-channel is plausible"
    } else {
        "no significant timing signal at this sample size"
    }
}

fn round2(x: f64) -> f64 {
    (x * ROUND_2_SCALE).round() / ROUND_2_SCALE
}

// Sign test on the pairs: with no difference, each non-tied pair is equally likely
// to go either way, so the slower count sits within 3 sigma of n/2.
const Z_THRESHOLD: f64 = 3.0;
const HALF: f64 = 0.5;

struct Signs {
    pub a_slower: usize,
    pub b_slower: usize,
}

fn signs(a: &[u64], b: &[u64]) -> Signs {
    let pairs = || a.iter().zip(b);
    Signs {
        a_slower: pairs().filter(|(x, y)| x > y).count(),
        b_slower: pairs().filter(|(x, y)| x < y).count(),
    }
}

fn detect(s: &Signs) -> bool {
    let n = (s.a_slower + s.b_slower) as f64;
    (s.a_slower as f64 - n * HALF).abs() > Z_THRESHOLD * n.sqrt() * HALF
}

#[cfg(test)]
mod tests {
    use super::{detect, signs};

    // Equal inputs split the pairs about evenly: no signal (false-positive guard).
    #[test]
    fn an_even_split_clears() {
        let a = [10, 12, 9, 11, 10, 13, 9, 12, 11, 10];
        let b = [11, 11, 10, 10, 12, 12, 10, 11, 10, 11];
        assert!(!detect(&signs(&a, &b)));
    }

    // A small delay present in nearly every pair flags, even when a few pairs
    // are swamped by a large outlier (load), which a mean or stddev rule is not.
    #[test]
    fn a_consistent_delay_flags_despite_outliers() {
        let mut a: Vec<u64> = (0..60).map(|i| 1500 + i).collect();
        let mut b: Vec<u64> = (0..60).collect();
        b[3] = 75_000;
        b[17] = 40_000;
        a[40] = 0;
        assert!(detect(&signs(&a, &b)));
        a.clear();
        b.clear();
        assert!(!detect(&signs(&a, &b)));
    }

    // Ties carry no direction and are left out of the count.
    #[test]
    fn identical_pairs_clear() {
        assert!(!detect(&signs(&[5; 30], &[5; 30])));
    }
}
