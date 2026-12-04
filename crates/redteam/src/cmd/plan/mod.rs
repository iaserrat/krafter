//! `krafter red-team plan` — the work queue. Every static finding becomes one
//! ordered step with the probe that can prove it and the exact command, so an
//! agent executes a plan instead of inventing 14 command lines. What the plan
//! cannot know (the parameter name, the token) is listed as `missing`.

use crate::cmd::{ledger, scan, triage};
use serde_json::json;
use std::collections::BTreeMap;

mod steps;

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
        return print_brief(&steps);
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

#[derive(clap::Args)]
pub struct Args {
    /// Live target. Without it every step is marked as missing a base URL.
    #[arg(long)]
    pub base_url: Option<String>,

    /// Keep at most N steps.
    #[arg(long)]
    pub max: Option<usize>,

    /// At most ten lines, one per step.
    #[arg(long)]
    pub brief: bool,
}

// One numbered line per step, for a terminal rather than a document.

/// One numbered line per step, for a terminal rather than a document.
fn print_brief(steps: &[Step]) -> anyhow::Result<()> {
    for (n, step) in steps.iter().enumerate() {
        println!(
            "{}. [{}] {} {}:{} -> {}  (missing: {})",
            n + 1,
            step.severity,
            step.class,
            step.file,
            step.line,
            step.probe,
            if step.missing.is_empty() {
                "nothing".to_string()
            } else {
                step.missing.join(", ")
            }
        );
    }
    Ok(())
}

// Findings to ordered steps: the probe, the command, and what the plan cannot
// know yet.

const SEVERITY_ORDER: &[&str] = &["critical", "high", "medium", "low"];
/// Severity rank for a severity the table does not name: last.
const UNRANKED: usize = 9;

fn build(
    findings: &[scan::Finding],
    routes: &Routes,
    statuses: &BTreeMap<String, String>,
    base_url: Option<&str>,
    has_b: bool,
) -> Vec<Step> {
    let mut steps: Vec<Step> = findings
        .iter()
        .filter_map(|f| {
            let template = steps::template(f.rule.class)?;
            let hint = nearest_route(routes.get(&f.path), f.line);
            let mut missing: Vec<&'static str> = template
                .needs
                .iter()
                .copied()
                .filter(|need| match *need {
                    "base_url" => base_url.is_none(),
                    "route" => hint.is_none(),
                    "identity_b" => !has_b,
                    _ => true,
                })
                .collect();
            missing.sort();
            missing.dedup();
            let route = hint
                .as_ref()
                .map(|h| h.path.clone())
                .unwrap_or("<ROUTE>".into());
            let command = template
                .command
                .replace("$BASE", base_url.unwrap_or("$BASE_URL"))
                .replace("<ROUTE>", &route);
            // A manual step is an instruction, not a probe invocation: prefixing
            // it with `krafter red-team` would turn it into a shell comment.
            let full = if template.probe == crate::cmd::attack::MANUAL {
                command
            } else {
                let mut full = String::from("krafter red-team ");
                if template.mutating {
                    full.push_str("--mutating ");
                }
                full.push_str(&format!("--finding {} ", f.id));
                full.push_str(&command);
                full
            };
            Some(Step {
                id: f.id.clone(),
                class: f.rule.class,
                severity: f.rule.severity,
                file: f.path.clone(),
                line: f.line,
                probe: template.probe,
                command: full,
                mutating: template.mutating,
                consent: template.consent,
                missing,
                ledger: statuses
                    .get(&f.id)
                    .cloned()
                    .unwrap_or_else(|| "untested".into()),
            })
        })
        .collect();
    steps.sort_by(|a, b| {
        let rank = |s: &str| {
            SEVERITY_ORDER
                .iter()
                .position(|x| *x == s)
                .unwrap_or(UNRANKED)
        };
        rank(a.severity)
            .cmp(&rank(b.severity))
            .then(
                a.ledger
                    .starts_with("PROVEN")
                    .cmp(&b.ledger.starts_with("PROVEN")),
            )
            .then((a.file.as_str(), a.line).cmp(&(b.file.as_str(), b.line)))
    });
    steps
}

// The route each changed file serves, from triage's hits, so a step can name
// the endpoint instead of a placeholder.

/// One route a changed file declares.
#[derive(Clone)]
struct Route {
    pub line: u32,
    pub path: String,
}

/// A file's routes, keyed by its repository-relative path.
type Routes = BTreeMap<String, Vec<Route>>;

fn route_hints(hits: &triage::HitsByFile) -> Routes {
    let mut out: Routes = BTreeMap::new();
    for (path, file_hits) in hits {
        for hit in file_hits {
            if hit.kind != triage::rules::Kind::Route {
                continue;
            }
            let Some(route) = hit.route.clone() else {
                continue;
            };
            out.entry(path.clone()).or_default().push(Route {
                line: hit.line,
                path: route,
            });
        }
    }
    out
}

/// The route declared closest to a changed line.
fn nearest_route(routes: Option<&Vec<Route>>, line: u32) -> Option<Route> {
    routes?
        .iter()
        .min_by_key(|route| route.line.abs_diff(line))
        .cloned()
}

// One step of the plan: what to prove, how, and what is still unknown.

pub struct Step {
    pub id: String,
    pub class: &'static str,
    pub severity: &'static str,
    pub file: String,
    pub line: u32,
    pub probe: &'static str,
    pub command: String,
    pub mutating: bool,
    pub consent: bool,
    pub missing: Vec<&'static str>,
    pub ledger: String,
}

#[cfg(test)]
mod tests;
