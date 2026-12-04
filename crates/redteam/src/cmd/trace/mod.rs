//! `krafter red-team trace` — the static path from one handler input to the
//! sinks it reaches, across function calls in the repository. Partial by
//! construction: every edge it cannot resolve is listed, never guessed away.

use crate::cmd;
use parse::Entry;
use regex::Regex;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

mod parse;
mod walk;

/// Calls followed from the entry, so a cycle cannot loop forever.
const MAX_DEPTH: usize = 3;
const MAX_HOPS: usize = 60;
const BODY_LINES: usize = 400;

#[derive(clap::Args)]
pub struct Args {
    /// Handler to start from, as `path:line`.
    #[arg(long, value_name = "path:line")]
    pub entry: String,

    /// Input to follow. Omitted: every request-shaped name in the handler.
    #[arg(long)]
    pub param: Option<String>,

    /// Repository root (default: git toplevel of the current directory).
    #[arg(long)]
    pub repo: Option<std::path::PathBuf>,
}

pub fn run(a: Args) -> anyhow::Result<()> {
    let repo_ctx = repo::Flags {
        repo: a.repo.clone(),
        base: None,
        scope: None,
    }
    .resolve()?;
    let entry = Entry::parse(&a.entry)?;
    if !repo_ctx.repo.join(&entry.path).exists() {
        anyhow::bail!("--entry {}: no such file in the repository", a.entry);
    }
    let index = Index::build(&repo_ctx.repo)?;
    let mut tracer = Tracer::new(&repo_ctx.repo, &index);
    tracer.walk(&entry.path, entry.line, a.param.as_deref());
    cmd::emit(&json!({
        "tool": "trace",
        "schema": "krafter.red-team.trace/v1",
        "entry": a.entry,
        "param": a.param,
        "hops": tracer.hops.iter().map(Hop::json).collect::<Vec<_>>(),
        "sinks": tracer.sinks.iter().map(Sink::json).collect::<Vec<_>>(),
        "controls": tracer.controls.iter().map(Control::json).collect::<Vec<_>>(),
        "alternate_routes": [],
        "unresolved": tracer.unresolved.iter().cloned().collect::<Vec<_>>(),
        "partial": !tracer.unresolved.is_empty(),
        "note": "static path, not proof: hops are resolved by name across the repository, not through imports; a sink is reachable only if every hop holds at runtime",
    }));
    Ok(())
}

// What a statement is: a request-shaped name, a guard or control, a sink
// class from the rule table, and the callees it names.

/// Calls that guard or validate input, and the kind of control each is.
const GUARDS: &[&str] = &[
    "authorize",
    "authorize!",
    "require_auth",
    "require_role",
    "is_admin",
    "check_owner",
    "checkownership",
    "ownership",
    "can_access",
    "validate",
    "sanitize",
    "escape",
    "encode",
    "parse_int",
    "schema.parse",
    "validator",
];

/// Names that look like request input in a handler body.
const REQUEST_NAMES: &[&str] = &[
    "req", "request", "params", "query", "body", "form", "args", "data",
];

/// Words that look like calls but are not defined in the repository.
const NOT_CALLEES: &[&str] = &[
    "if", "for", "while", "match", "switch", "return", "print", "println", "format", "len", "Ok",
    "Err", "Some", "None",
];

fn request_names(body: &[&str]) -> Vec<String> {
    let mut names: BTreeSet<String> = BTreeSet::new();
    for line in body {
        for token in line.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.')) {
            if REQUEST_NAMES.contains(&token) {
                names.insert(token.to_string());
            }
        }
    }
    names.into_iter().collect()
}

fn control(line: &str) -> Option<&'static str> {
    let lower = line.to_lowercase();
    let guard = GUARDS.iter().find(|g| lower.contains(*g))?;
    Some(match *guard {
        "authorize" | "authorize!" | "require_auth" | "require_role" | "is_admin" => "auth",
        "check_owner" | "checkownership" | "ownership" | "can_access" => "ownership",
        "validate" | "schema.parse" | "validator" | "parse_int" => "validation",
        _ => "encoding",
    })
}

fn sink_class(
    lang: &'static crate::cmd::scan::rules::Lang,
    statement: &str,
) -> Option<&'static str> {
    for rule in lang.rules() {
        let Ok(pattern) = Regex::new(rule.sink) else {
            continue;
        };
        if pattern.is_match(statement) {
            return Some(rule.class);
        }
    }
    None
}

fn called_names(statement: &str) -> Vec<String> {
    let Ok(call) = Regex::new(r"([A-Za-z_][A-Za-z0-9_]*)\s*\(") else {
        return Vec::new();
    };
    call.captures_iter(statement)
        .map(|c| c[1].to_string())
        .filter(|n| !NOT_CALLEES.contains(&n.as_str()))
        .collect()
}

// Every function definition in the repository, by name: the call graph the
// tracer can follow without a type checker.

struct Index {
    pub definitions: BTreeMap<String, Vec<(String, usize)>>,
}

impl Index {
    fn build(repo: &Path) -> anyhow::Result<Index> {
        let definition = Regex::new(
            r"(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?(?:export\s+)?(?:default\s+)?(?:fn|def|func|function)\s+([A-Za-z_][A-Za-z0-9_]*)",
        )?;
        let mut definitions: BTreeMap<String, Vec<(String, usize)>> = BTreeMap::new();
        for path in repo::git(repo, &["ls-files"])?.lines() {
            let Some(bytes) = repo::source::read_source(&repo.join(path)) else {
                continue;
            };
            let text = String::from_utf8_lossy(&bytes);
            for capture in definition.captures_iter(&text) {
                let whole = capture.get(0).expect("whole match");
                let line = text[..whole.start()].lines().count() + 1;
                definitions
                    .entry(capture[1].to_string())
                    .or_default()
                    .push((path.to_string(), line));
            }
        }
        Ok(Index { definitions })
    }
}

// The JSON shape of one hop, sink or control.

impl Hop {
    fn json(&self) -> serde_json::Value {
        json!({"path": self.path, "line": self.line, "what": self.what})
    }
}

impl Sink {
    fn json(&self) -> serde_json::Value {
        json!({
            "path": self.path, "line": self.line, "class": self.class,
            "statement": self.statement,
            "id": repo::id::make('r', self.class, &self.path, "", 0),
        })
    }
}

impl Control {
    fn json(&self) -> serde_json::Value {
        json!({"path": self.path, "line": self.line, "kind": self.kind})
    }
}

// What a trace records: hops, sinks, controls, and the state the walk carries.

/// Characters of a sink statement kept as evidence.
const STATEMENT_CHARS: usize = 120;

struct Hop {
    path: String,
    line: usize,
    what: String,
}

struct Sink {
    path: String,
    line: usize,
    class: &'static str,
    statement: String,
}

struct Control {
    path: String,
    line: usize,
    kind: &'static str,
}

struct Tracer<'a> {
    repo: &'a Path,
    index: &'a Index,
    hops: Vec<Hop>,
    sinks: Vec<Sink>,
    controls: Vec<Control>,
    unresolved: BTreeSet<String>,
    visited: BTreeSet<String>,
}

impl<'a> Tracer<'a> {
    fn new(repo: &'a Path, index: &'a Index) -> Self {
        Self {
            repo,
            index,
            hops: Vec::new(),
            sinks: Vec::new(),
            controls: Vec::new(),
            unresolved: BTreeSet::new(),
            visited: BTreeSet::new(),
        }
    }
    /// Record a sink, and say so when no input is visible on its line.
    fn sink(
        &mut self,
        path: &str,
        number: usize,
        lang: &'static crate::cmd::scan::rules::Lang,
        statement: &str,
        sources: &[String],
    ) {
        let Some(class) = sink_class(lang, statement) else {
            return;
        };
        let takes_input = sources.iter().any(|s| statement.contains(s.as_str()));
        self.sinks.push(Sink {
            path: path.to_string(),
            line: number,
            class,
            statement: statement.trim().chars().take(STATEMENT_CHARS).collect(),
        });
        if !takes_input {
            self.unresolved.insert(format!(
                "{path}:{number}: sink without a visible input on this line; confirm the data flow by reading it"
            ));
        }
    }
}

#[cfg(test)]
mod tests;
