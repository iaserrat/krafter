//! The triage document: what the app exposes, what the change touched, and what
//! the scanner could not read.

use super::classify::Change;
use super::rules::Kind;
use super::scan::HitsByFile;
use crate::cmd;
use serde_json::json;
use std::collections::BTreeSet;

const MAX_ROUTES: usize = 500;
const MAX_GUARDS: usize = 200;
const GUARD_WINDOW_BELOW: u32 = 3;

pub fn emit(
    ctx: &repo::Ctx,
    scope: &repo::Scope,
    hits: &HitsByFile,
    changes: &[Change],
    unmeasured: &[String],
) {
    cmd::emit(&document(ctx, scope, hits, changes, unmeasured));
}

/// The same result without printing: `check` and the hooks compose documents.
pub fn document(
    ctx: &repo::Ctx,
    scope: &repo::Scope,
    hits: &HitsByFile,
    changes: &[Change],
    unmeasured: &[String],
) -> serde_json::Value {
    let mut languages = BTreeSet::new();
    let mut frameworks = BTreeSet::new();
    let mut guards = Vec::new();
    let mut routes = Vec::new();
    for (path, file_hits) in hits {
        if let Some(language) = super::rules::language_for(path) {
            languages.insert(language.name);
        }
        for hit in file_hits {
            frameworks.insert(hit.framework);
            match hit.kind {
                Kind::Guard => {
                    guards.push(json!({"path": path, "line": hit.line, "what": hit.detail}))
                }
                Kind::Route => routes.push(json!({
                    "method": hit.method, "path": hit.route, "framework": hit.framework,
                    "handler": {"path": path, "line": hit.line},
                    "guards": guards_above(file_hits, hit.line),
                })),
                _ => {}
            }
        }
    }
    let changed: Vec<serde_json::Value> = changes
        .iter()
        .map(|c| {
            json!({
                "id": c.id, "path": c.path, "line": c.line, "class": c.class,
                "framework": c.framework, "method": c.method, "route": c.route,
                "detail": c.detail, "actor": serde_json::Value::Null,
            })
        })
        .collect();
    json!({
        "tool": "triage",
        "scope": {
            "mode": scope.label(), "base": ctx.base, "repo": ctx.repo.to_string_lossy(),
        },
        "stack": {"languages": languages, "frameworks": frameworks},
        "auth_contexts": guards.into_iter().take(MAX_GUARDS).collect::<Vec<_>>(),
        "routes": routes.into_iter().take(MAX_ROUTES).collect::<Vec<_>>(),
        "changed": changed,
        "unmeasured": unmeasured.iter().map(|p| json!({"path": p, "reason": "no static parser for this language"})).collect::<Vec<_>>(),
        "note": "actor is null: resolve it from auth_contexts; the tool does not guess reachability",
    })
}

/// Guards near a route registration: any above it in the same file, plus the
/// three lines below, where a Python/FastAPI decorator's `Depends(...)` sits.
/// Cross-file middleware is not attributed: claiming a guard that may not apply
/// would be a guess.
fn guards_above(file_hits: &[super::scan::Hit], line: u32) -> Vec<String> {
    let mut guards: Vec<String> = file_hits
        .iter()
        .filter(|h| h.kind == Kind::Guard && h.line <= line + GUARD_WINDOW_BELOW)
        .map(|h| h.detail.clone())
        .collect();
    guards.dedup();
    guards
}
