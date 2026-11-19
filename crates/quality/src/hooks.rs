//! What the `post-edit` hook asks per file: the functions this change pushed
//! above the repo's p95, and whether the engine parses the path at all.

use crate::calibration;
use crate::cmd;

/// One function the edit pushed above the repo's p95, for the `post-edit` hook.
pub struct Regression {
    pub path: String,
    pub function: String,
    pub line: usize,
    pub before: f64,
    pub after: f64,
    pub percentile: f64,
}

/// Functions in `path` that this change pushed above the repo's p95 cognitive
/// complexity and that went up, using the cached calibration. Empty when the
/// file has no such function; this is the whole-file unit the hook measures.
pub fn file_regressions(
    ctx: &repo::Ctx,
    path: &str,
    calibration: &calibration::Calibration,
) -> Vec<Regression> {
    use crate::engine::pair::{Change, pair_functions};
    let Ok(before_side) = ctx.scope.before_side(&ctx.repo, &ctx.base) else {
        return Vec::new();
    };
    let after_side = ctx.scope.after_side();
    let before = cmd::functions_on(&before_side, &ctx.repo, path);
    let after = cmd::functions_on(&after_side, &ctx.repo, path);
    let mut out = Vec::new();
    for p in pair_functions(path, &before, &after) {
        let Some(a) = p.after.as_ref() else {
            continue;
        };
        let b = p.before.as_ref().map(|m| m.cognitive).unwrap_or(0.0);
        if p.change == Change::Removed || a.cognitive <= b {
            continue;
        }
        let percentile = calibration::percentile(calibration, a.cognitive);
        if percentile < crate::util::defaults::P95 {
            continue;
        }
        out.push(Regression {
            path: path.to_string(),
            function: p.name.clone(),
            line: a.start_line,
            before: b,
            after: a.cognitive,
            percentile,
        });
    }
    out
}
