//! `krafter red-team plan` — the work queue. Every static finding becomes one
//! ordered step with the probe that can prove it and the exact command, so an
//! agent executes a plan instead of inventing 14 command lines. What the plan
//! cannot know (the parameter name, the token) is listed as `missing`.

mod args;
mod brief;
mod build;
mod routes;
mod step;
mod steps;

pub use step::Step;

#[cfg(test)]
mod tests;

pub use args::Args;

use crate::cmd::ledger;
use crate::cmd::{scan, triage};
use build::build;
use routes::route_hints;
use serde_json::json;
use std::collections::BTreeMap;

pub fn run(args: Args, ctx: &repo::Ctx, net: &crate::config::Ctx) -> anyhow::Result<()> {
    let scope = &ctx.scope;
    let (findings, _) = scan::collect(ctx, scope, scan::rank("low"), None)?;
    let (hits, changes, unmeasured) = triage::collect(ctx, scope)?;
    let routes = route_hints(&hits);
    let statuses = ledger::statuses();
    let has_b = net.profiles.contains_key("b");
    let accepted = repo::accepted::ids(&ctx.repo);
    let mut steps = build(
        &findings,
        &routes,
        &statuses,
        args.base_url.as_deref(),
        has_b,
    );
    steps.retain(|s| !accepted.contains(&s.id));
    if let Some(max) = args.max {
        steps.truncate(max);
    }
    if args.brief {
        return brief::print_brief(&steps);
    }
    let rows: Vec<serde_json::Value> = steps
        .iter()
        .map(|s| {
            json!({
                "id": s.id, "phase": "prove", "class": s.class, "severity": s.severity,
                "file": s.file, "line": s.line, "probe": s.probe,
                "command": s.command, "manual": s.probe == "manual",
                "needs_mutating": s.mutating,
                "needs_consent": s.consent, "missing": s.missing, "ledger": s.ledger,
            })
        })
        .collect();
    let review: Vec<serde_json::Value> = changes
        .iter()
        .map(|c| {
            json!({
                "phase": "review", "id": c.id, "class": c.class, "framework": c.framework,
                "method": c.method, "route": c.route, "file": c.path, "line": c.line,
                "note": "changed surface: read the handler before probing",
            })
        })
        .collect();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for step in &steps {
        *counts.entry(step.severity).or_default() += 1;
    }
    crate::cmd::emit(&json!({
        "tool": "plan",
        "scope": {"mode": scope.label(), "base": ctx.base, "repo": ctx.repo.to_string_lossy()},
        "base_url": args.base_url,
        "counts": counts,
        "steps": rows,
        "review": review,
        "unmeasured": unmeasured,
        "note": "fill <ROUTE>, <PARAM>, <TOKEN>, <SECRET> from the handler the step names; a step with needs_mutating requires --mutating and the user's yes",
    }));
    Ok(())
}
