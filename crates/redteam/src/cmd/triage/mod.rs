//! `krafter red-team triage` — the static half: what the app exposes, and which
//! of it the change touched. No network.

use crate::cmd;
use regex::Regex;
use rules::{Kind, Language, Rule};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

pub mod rules;

pub fn run(_args: Args, ctx: &repo::Ctx) -> anyhow::Result<()> {
    let scope = &ctx.scope;
    let (hits, changes, unmeasured) = collect(ctx, scope)?;
    emit(ctx, scope, &hits, &changes, &unmeasured);
    Ok(())
}

/// The route table and the changed surface, without printing.
pub(crate) fn collect(
    ctx: &repo::Ctx,
    scope: &repo::Scope,
) -> anyhow::Result<(HitsByFile, Vec<Change>, Vec<String>)> {
    let files = scope.changed_files(&ctx.repo, &ctx.base)?;
    let lines = scope.changed_lines(&ctx.repo, &ctx.base)?;
    let changed_paths: Vec<String> = files
        .iter()
        .filter(|f| !f.new.is_empty())
        .map(|f| f.new.clone())
        .collect();

    let scanner = Scanner::new();
    let mut hits: HitsByFile = BTreeMap::new();
    for path in sources(&ctx.repo, &changed_paths) {
        if rules::language_for(&path).is_none() || rules::is_test_path(&path) {
            continue;
        }
        let Some(bytes) = repo::source::read_source(&ctx.repo.join(&path)) else {
            continue;
        };
        let found = scanner.scan(&path, &String::from_utf8_lossy(&bytes));
        if !found.is_empty() {
            hits.insert(path, found);
        }
    }
    let changes = changed(&hits, &lines, &changed_paths);
    let unmeasured: Vec<String> = changed_paths
        .iter()
        .filter(|p| {
            let ext = p.rsplit('.').next().unwrap_or("");
            rules::language_for(p).is_none()
                && crate::cmd::exts::UNSUPPORTED_CODE_EXTS.contains(&ext)
        })
        .cloned()
        .collect();
    eprintln!(
        "krafter: triage: scope {} ({} changed file(s)), {} route(s), {} change(s)",
        scope.label(),
        changed_paths.len(),
        hits.values()
            .flatten()
            .filter(|h| h.kind == rules::Kind::Route)
            .count(),
        changes.len()
    );
    Ok((hits, changes, unmeasured))
}

/// Tracked files plus the scope's new files: routes often live outside the diff.
fn sources(repo: &std::path::Path, changed: &[String]) -> Vec<String> {
    let mut paths: Vec<String> = repo::git(repo, &["ls-files"])
        .map(|out| out.lines().map(str::to_string).collect())
        .unwrap_or_default();
    for path in changed {
        if !paths.contains(path) {
            paths.push(path.clone());
        }
    }
    paths.sort();
    paths.dedup();
    paths
}

/// Static triage takes no flags of its own: the change it measures is the
/// group's `--scope`.
#[derive(clap::Args)]
pub struct Args;

// Which of the app's static facts the change touched, with a stable id.

pub struct Change {
    pub id: String,
    pub path: String,
    pub line: u32,
    pub class: &'static str,
    pub framework: &'static str,
    pub method: Option<String>,
    pub route: Option<String>,
    pub detail: String,
}

/// A hit belongs to the change when its line is one the scope touched. A file
/// with no attributable lines (new and untracked) counts whole.
pub fn changed(
    hits: &BTreeMap<String, Vec<Hit>>,
    lines: &BTreeMap<String, Vec<u32>>,
    files: &[String],
) -> Vec<Change> {
    let mut out = Vec::new();
    let mut seen: BTreeMap<(String, String, String), u32> = BTreeMap::new();
    for path in files {
        let Some(file_hits) = hits.get(path) else {
            continue;
        };
        let touched = lines.get(path);
        for hit in file_hits {
            if let Some(touched) = touched
                && !touched.contains(&hit.line)
            {
                continue;
            }
            let key = (
                hit.kind.as_str().to_string(),
                path.clone(),
                hit.symbol.clone(),
            );
            let n = seen.entry(key).or_insert(0);
            let id = repo::id::make('r', hit.kind.as_str(), path, &hit.symbol, *n);
            *n += 1;
            out.push(Change {
                id,
                path: path.clone(),
                line: hit.line,
                class: hit.kind.as_str(),
                framework: hit.framework,
                method: hit.method.clone(),
                route: hit.route.clone(),
                detail: hit.detail.clone(),
            });
        }
    }
    out.sort_by(|a, b| (a.path.as_str(), a.line, a.class).cmp(&(b.path.as_str(), b.line, b.class)));
    out
}

// The triage document: what the app exposes, what the change touched, and what
// the scanner could not read.

const MAX_ROUTES: usize = 500;
const MAX_GUARDS: usize = 200;
const GUARD_WINDOW_BELOW: u32 = 3;

fn emit(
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
        if let Some(language) = rules::language_for(path) {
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
fn guards_above(file_hits: &[Hit], line: u32) -> Vec<String> {
    let mut guards: Vec<String> = file_hits
        .iter()
        .filter(|h| h.kind == Kind::Guard && h.line <= line + GUARD_WINDOW_BELOW)
        .map(|h| h.detail.clone())
        .collect();
    guards.dedup();
    guards
}

// Apply the rule table to a file and return line-numbered hits.

pub(crate) struct Scanner {
    compiled: Vec<(&'static Rule, &'static Language, Regex)>,
}

impl Scanner {
    pub fn new() -> Self {
        let mut compiled = Vec::new();
        for language in rules::LANGUAGES {
            for rule in language.rules {
                let re = Regex::new(rule.pattern)
                    .unwrap_or_else(|e| panic!("rule '{}' does not compile: {e}", rule.pattern));
                compiled.push((rule, language, re));
            }
        }
        Self { compiled }
    }

    pub fn scan(&self, path: &str, text: &str) -> Vec<Hit> {
        let Some(language) = rules::language_for(path) else {
            return Vec::new();
        };
        let mut hits: Vec<Hit> = Vec::new();
        let mut seen: std::collections::BTreeSet<(u32, Kind, usize)> = Default::default();
        for (rule, owner, re) in &self.compiled {
            if owner.name != language.name || !rules::applies(rule, path) {
                continue;
            }
            for m in re.find_iter(text) {
                let line = line_of(text, m.start());
                if !seen.insert((line, rule.kind, m.start())) {
                    continue;
                }
                hits.push(make_hit(rule, path, line, m.as_str(), re, text));
            }
        }
        hits.sort_by_key(|h| (h.line, h.kind));
        hits
    }
}

pub type HitsByFile = std::collections::BTreeMap<String, Vec<Hit>>;

// One hit: kind, line, symbol, method, route, and the matched text.

/// Characters of the matched text kept as the detail.
const DETAIL_CHARS: usize = 80;

#[derive(Clone, Debug)]
pub struct Hit {
    pub kind: Kind,
    /// Enclosing definition at the hit, for a stable id.
    pub symbol: String,
    pub framework: &'static str,
    pub line: u32,
    pub method: Option<String>,
    pub route: Option<String>,
    pub detail: String,
}

fn make_hit(rule: &Rule, path: &str, line: u32, matched: &str, re: &Regex, text: &str) -> Hit {
    let capture = |group: Option<usize>| {
        group
            .and_then(|g| re.captures(matched).and_then(|c| c.get(g)))
            .map(|c| c.as_str().to_string())
    };
    let method = capture(rule.method_group)
        .map(|m| m.to_ascii_uppercase())
        .filter(|m| m != "ALL" && m != "ANY")
        .or_else(|| infer_method(matched));
    let route = match rule.kind {
        Kind::Route => capture(rule.route_group)
            .or_else(|| next_route(path))
            .map(|r| normalize_route(&r)),
        _ => None,
    };
    Hit {
        kind: rule.kind,
        symbol: repo::id::enclosing(text, line).unwrap_or_default(),
        framework: rule.framework,
        line,
        method,
        route,
        detail: matched.trim().chars().take(DETAIL_CHARS).collect(),
    }
}

// The HTTP verb and route a hit carries, when the framework makes them literal.

fn infer_method(matched: &str) -> Option<String> {
    let upper = matched.to_ascii_uppercase();
    ["POST", "PUT", "PATCH", "DELETE", "GET"]
        .iter()
        .find(|m| upper.contains(&format!("{m}(")))
        .map(|m| m.to_string())
}

/// A Next.js route handler has no path in the source: the file path is the route.
fn next_route(path: &str) -> Option<String> {
    let rest = path.strip_prefix("app/")?.strip_suffix("/route.ts")?;
    Some(rest.replace('[', ":").replace(']', ""))
}

fn normalize_route(raw: &str) -> String {
    let route = raw.trim();
    let route = route
        .strip_suffix('/')
        .filter(|r| !r.is_empty())
        .unwrap_or(route);
    if route.starts_with('/') {
        route.to_string()
    } else {
        format!("/{route}")
    }
}

fn line_of(text: &str, idx: usize) -> u32 {
    text.as_bytes()[..idx]
        .iter()
        .filter(|b| **b == b'\n')
        .count() as u32
        + 1
}

#[cfg(test)]
mod tests;
