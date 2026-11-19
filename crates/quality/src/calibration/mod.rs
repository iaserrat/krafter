//! The repository's own complexity distribution, cached per commit so the
//! `post-edit` hook answers in milliseconds instead of re-parsing every file.
//! One JSON file per commit under `$KRAFTER_HOME/cache/<repo>/`.

mod cache;

pub use cache::{prune_other, warm};

use anyhow::Result;

/// The distribution a function is ranked against, and where it came from.
pub struct Calibration {
    pub cognitive_sorted: Vec<f64>,
    /// Commit the numbers were measured at: `HEAD` unless an ancestor was used.
    pub commit: String,
}

pub fn load_or_build(ctx: &repo::Ctx) -> Result<Calibration> {
    let head = repo::git(&ctx.repo, &["rev-parse", "HEAD"])
        .unwrap_or_default()
        .trim()
        .to_string();
    if head.is_empty() {
        return Ok(Calibration {
            cognitive_sorted: build(ctx)?,
            commit: String::new(),
        });
    }
    if let Some(sorted) = cache::read(&ctx.repo, &head) {
        return Ok(Calibration {
            cognitive_sorted: sorted,
            commit: head,
        });
    }
    if let Some((commit, sorted)) = cache::ancestor(&ctx.repo, &head) {
        return Ok(Calibration {
            cognitive_sorted: sorted,
            commit,
        });
    }
    let sorted = build(ctx)?;
    cache::write(&ctx.repo, &head, &sorted);
    Ok(Calibration {
        cognitive_sorted: sorted,
        commit: head,
    })
}

/// Percentile of `value` within the cached distribution.
pub fn percentile(calibration: &Calibration, value: f64) -> f64 {
    crate::util::stats::percentile_rank(&calibration.cognitive_sorted, value)
}

fn build(ctx: &repo::Ctx) -> Result<Vec<f64>> {
    let scanned = crate::cmd::analyze_tracked(&ctx.repo)?;
    let mut sorted: Vec<f64> = scanned
        .iter()
        .flat_map(|f| f.functions.iter().map(|m| m.cognitive))
        .collect();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Ok(sorted)
}
