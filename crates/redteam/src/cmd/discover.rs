use crate::cmd::ledger::row::{COULD_NOT_REPRODUCE, INCONCLUSIVE, LIKELY, Verdict};
use crate::config::Ctx;
use crate::{cmd, http};
use futures::{StreamExt, stream};
use serde_json::json;
use std::path::PathBuf;

// Two random non-existent paths, deliberately short and long, so the soft-404
// calibration band brackets the realistic span of a path-echoing catch-all.
const SOFT_404_PROBE_SHORT: &str = "rtk404x";
const SOFT_404_PROBE_LONG: &str = "rtk-not-here-9q8w7e6r5t-zxcvbnmasdfghjklqwertyuiop";

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let base = base_url(&args, ctx)?;
    http::guard_target(&base, ctx.allow_remote, &ctx.allow_hosts)?;
    let client = http::build_client(&ctx.http)?;
    let paths = load(&args)?;
    let short = calibrate(&client, &base, SOFT_404_PROBE_SHORT).await;
    let long = calibrate(&client, &base, SOFT_404_PROBE_LONG).await;
    let soft404 = Baseline::calibrate(&short, &long);
    let reached = short.error.is_none() || long.error.is_none();
    eprintln!(
        "krafter: discover: {} paths against {base} (soft-404 = {}xx)",
        paths.len(),
        soft404.status_class,
    );
    let routes = run_paths(&args, ctx, &client, &base, paths, soft404).await;
    emit(base, soft404, routes, reached);
    Ok(())
}

async fn calibrate(client: &reqwest::Client, base: &str, path: &str) -> http::Outcome {
    http::send_once(
        client,
        &get(&format!("{base}/{path}")),
        http::NO_SNIPPET_LEN,
    )
    .await
}

fn base_url(args: &Args, ctx: &Ctx) -> anyhow::Result<String> {
    args.base
        .clone()
        .or_else(|| ctx.base_url.clone())
        .map(|base| base.trim_end_matches('/').to_string())
        .ok_or_else(|| anyhow::anyhow!("no base URL — pass --base or set http.base_url"))
}

async fn run_paths(
    args: &Args,
    ctx: &Ctx,
    client: &reqwest::Client,
    base: &str,
    paths: Vec<String>,
    soft404: Baseline,
) -> Vec<serde_json::Value> {
    stream::iter(
        paths
            .into_iter()
            .map(|path| probe(client.clone(), base.to_string(), path, soft404)),
    )
    .buffer_unordered(args.concurrency.unwrap_or(ctx.concurrency))
    .filter_map(|x| async move { x })
    .collect()
    .await
}

async fn probe(
    client: reqwest::Client,
    base: String,
    path: String,
    soft404: Baseline,
) -> Option<serde_json::Value> {
    let url = format!("{}/{}", base, path.trim_start_matches('/'));
    let outcome = http::send_once(&client, &get(&url), http::NO_SNIPPET_LEN).await;
    // A denied (401/403) response is always a live, protected route — never let
    // it collapse into the 404 baseline (all 4xx share one status class).
    let denied = http::is_denied(outcome.status);
    let distinct = outcome.status != http::NOT_FOUND && !soft404.indistinguishable(&outcome);
    let live = outcome.error.is_none() && (denied || distinct);
    live.then(|| route(path, url, outcome))
}

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub base: Option<String>,
    #[arg(long)]
    pub wordlist: Option<PathBuf>,
    #[arg(long)]
    pub concurrency: Option<usize>,
}

fn load(args: &Args) -> anyhow::Result<Vec<String>> {
    if let Some(path) = &args.wordlist {
        let text = std::fs::read_to_string(path)?;
        return Ok(text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect());
    }
    Ok(BUILTIN.iter().map(|s| s.to_string()).collect())
}

const BUILTIN: &[&str] = &[
    "admin",
    "administrator",
    "login",
    "api",
    "api/v1",
    "actuator",
    "actuator/health",
    "debug",
    "status",
    "metrics",
    "swagger.json",
    "swagger-ui",
    "openapi.json",
    ".env",
    ".git/config",
    ".git/HEAD",
    "config.json",
    "backup.zip",
    "backup.sql",
    "robots.txt",
    ".well-known/security.txt",
    "phpinfo.php",
    "server-status",
    "wp-admin",
    "console",
    "graphql",
    "internal",
    "private",
    "test",
    "dev",
];

fn route(path: String, url: String, outcome: http::Outcome) -> serde_json::Value {
    json!({
        "path": path, "url": url, "status": outcome.status,
        "body_len": outcome.body_len, "content_type": outcome.content_type,
        "redirect": outcome.location, "sensitive": is_sensitive_path(&path),
    })
}

fn emit(base: String, soft404: Baseline, routes: Vec<serde_json::Value>, reached: bool) {
    let sensitive = routes
        .iter()
        .filter(|r| r["sensitive"].as_bool().unwrap_or(false))
        .count();
    let verdict = verdict(routes.len(), sensitive, reached);
    cmd::emit(&json!({
        "tool": "discover", "base": base,
        "soft404": {"status_class": soft404.status_class, "base_len": soft404.len_bucket()},
        "found": routes.len(), "status": verdict.status, "verdict": verdict.text,
        "routes": routes,
    }));
}

/// A sensitive path is judged by its name, so it is LIKELY, never PROVEN.
fn verdict(found: usize, sensitive: usize, reached: bool) -> Verdict {
    if !reached {
        Verdict::new(
            INCONCLUSIVE,
            "INCONCLUSIVE: no response to the soft-404 calibration",
        )
    } else if sensitive > 0 {
        Verdict::new(
            LIKELY,
            format!("{found} live route(s); {sensitive} sensitive (admin/debug/config/secrets)"),
        )
    } else if found == 0 {
        Verdict::new(
            COULD_NOT_REPRODUCE,
            "no routes distinguishable from the soft-404 baseline",
        )
    } else {
        Verdict::new(
            COULD_NOT_REPRODUCE,
            format!("{found} live route(s) found, none sensitive"),
        )
    }
}

fn get(url: &str) -> http::RequestSpec {
    http::RequestSpec::new("GET", url)
}

fn is_sensitive_path(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    HOT.iter().any(|needle| path.contains(needle))
}

// An artifact or a privileged route that must not be publicly readable. A
// protocol endpoint (graphql, swagger, openapi, metrics) is a live route, not an
// exposure: a public GraphQL endpoint is a documented surface, not a leak.
const HOT: &[&str] = &[
    "admin", "debug", ".env", ".git", "backup", "actuator", "console", "internal", "private",
    "phpinfo",
];

// A probed body within this fraction of the calibration band is treated as the
// same dynamic-length catch-all response, not a distinct route.
const BAND_TOLERANCE_NUM: usize = 1;
const BAND_TOLERANCE_DEN: usize = 4;

/// Soft-404 baseline calibrated from two probes to distinct non-existent paths.
/// Carries a body-length band so a dynamic-length catch-all (SPA shell) is not
/// mistaken for a wall of live routes.
#[derive(Clone, Copy)]
struct Baseline {
    status_class: u16,
    low: usize,
    high: usize,
}

impl Baseline {
    fn calibrate(a: &http::Outcome, b: &http::Outcome) -> Self {
        let (low, high) = (a.body_len.min(b.body_len), a.body_len.max(b.body_len));
        Self {
            status_class: http::status_class(a.status),
            low,
            high,
        }
    }

    fn len_bucket(&self) -> usize {
        self.low
    }

    /// True when `outcome` looks like the baseline (same status class and a body
    /// length inside the tolerance-widened calibration band).
    fn indistinguishable(&self, outcome: &http::Outcome) -> bool {
        if http::status_class(outcome.status) != self.status_class {
            return false;
        }
        let span = self.high - self.low;
        let pad = (span * BAND_TOLERANCE_NUM / BAND_TOLERANCE_DEN).max(span);
        let lo = self.low.saturating_sub(pad);
        (lo..=self.high + pad).contains(&outcome.body_len)
    }
}

#[cfg(test)]
mod tests {
    use super::Baseline;
    use super::is_sensitive_path;
    use crate::http::Outcome;

    fn out(status: u16, body_len: usize) -> Outcome {
        Outcome {
            status,
            body_len,
            ..Default::default()
        }
    }

    #[test]
    fn dynamic_length_catch_all_stays_indistinguishable() {
        // 2xx baseline with a wide length band (short vs long echoed path).
        let base = Baseline::calibrate(&out(200, 110), &out(200, 614));
        // A mid-length 200 body must read as the same catch-all, not a new route.
        assert!(base.indistinguishable(&out(200, 314)));
    }

    #[test]
    fn distinct_status_class_is_not_baseline() {
        // 404 baseline: a 200 is a different status class -> a real route.
        let base = Baseline::calibrate(&out(404, 24), &out(404, 24));
        assert!(!base.indistinguishable(&out(200, 24)));
        // Same-class 401 DOES collapse here (all 4xx share a class); the denied
        // short-circuit in probe() is what surfaces it, asserted in tests/discover.rs.
        assert!(base.indistinguishable(&out(401, 24)));
    }

    #[test]
    fn flags_hot_paths_only() {
        for path in [
            "admin",
            "wp-admin",
            ".env",
            ".git/config",
            "actuator/health",
            "backup.zip",
        ] {
            assert!(is_sensitive_path(path), "{path} should be sensitive");
        }
        for path in ["robots.txt", "login", "status", ".well-known/security.txt"] {
            assert!(!is_sensitive_path(path), "{path} should not be sensitive");
        }
    }

    #[test]
    fn protocol_endpoints_are_routes_not_exposures() {
        for path in [
            "graphql",
            "swagger.json",
            "openapi.json",
            "metrics",
            "config",
        ] {
            assert!(
                !is_sensitive_path(path),
                "{path} is a live route, not a sensitive artifact"
            );
        }
    }
}
