//! Build the breaking-change candidate list: for every changed file, extract
//! the base-side contract (from the git blob) and the head-side contract (from
//! the working tree), then diff them. Files the engine parsed but krafter contract has no
//! contract rule for are reported unmeasured, never as a silent empty contract.

use crate::cmd::assess::classify;
use crate::cmd::assess::schema;
mod types;

pub use types::{Loaded, Unmeasured};

use crate::cmd::{self, Ctx};
use repo::ChangedFile;

const NO_RULE: &str = "language parsed but krafter contract has no rule for it (e.g. Go, C/C++)";

pub fn load(ctx: &Ctx) -> anyhow::Result<Loaded> {
    let reach = crate::reach::compute(&ctx.repo);
    let changed = ctx.scope.changed_files(&ctx.repo, &ctx.base)?;
    let before_side = ctx.scope.before_side(&ctx.repo, &ctx.base)?;
    let after_side = ctx.scope.after_side();
    let mut candidates = Vec::new();
    let mut unmeasured = Vec::new();
    for cf in &changed {
        let path = anchor_path(cf);
        let before = cmd::surface_on(&before_side, &ctx.repo, &cf.old);
        let after = cmd::surface_on(&after_side, &ctx.repo, &cf.new);
        if after.parse_ok && !after.vis_supported {
            unmeasured.push(Unmeasured {
                path: path.clone(),
                reason: NO_RULE,
            });
        }
        match schema::classify(&path) {
            schema::Wire::Unmeasured(reason) => {
                unmeasured.push(Unmeasured {
                    path: path.clone(),
                    reason,
                });
                continue;
            }
            schema::Wire::Measurable => {
                let read = |side: &repo::Side| {
                    side.read(&ctx.repo, &path)
                        .map(|b| String::from_utf8_lossy(&b).to_string())
                        .unwrap_or_default()
                };
                let (before, after) = (read(&before_side), read(&after_side));
                candidates.extend(schema::compare(&path, &before, &after));
                continue;
            }
            schema::Wire::NotWire => {}
        }
        let lang = if after.lang == "unsupported" {
            before.lang.as_str()
        } else {
            after.lang.as_str()
        };
        for mut candidate in classify::compare(&before.symbols, &after.symbols, &path, lang) {
            candidate.public = reach.is_public(&path, &candidate.symbol);
            candidate.exported_via = reach.via(&path).cloned();
            if !candidate.public {
                // Reachable only inside the package: not a caller-facing break.
                candidate.semver = crate::cmd::assess::model::NONE;
                candidate.breaking = false;
            }
            candidates.push(candidate);
        }
    }
    candidates.sort_by(|x, y| {
        y.breaking
            .cmp(&x.breaking)
            .then(x.reason.rank().cmp(&y.reason.rank()))
            .then_with(|| x.path.cmp(&y.path))
            .then(x.line.cmp(&y.line))
            .then_with(|| x.symbol.cmp(&y.symbol))
    });
    unmeasured.sort_by(|x, y| x.path.cmp(&y.path));
    Ok(Loaded {
        candidates,
        unmeasured,
    })
}

/// Removals carry an empty head path; anchor them at the base-side path.
fn anchor_path(cf: &ChangedFile) -> String {
    if cf.new.is_empty() {
        cf.old.clone()
    } else {
        cf.new.clone()
    }
}
