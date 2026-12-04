//! The proof ledger. A probe record and a finding row are the same row keyed by
//! finding id: probes append evidence, `add` classifies, `block` records a
//! legitimate stop, `check` is the gate the skill must pass.

use crate::cmd;
use anyhow::{Context, Result};
use clap::Subcommand;
use row::Row;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) mod row;

/// `krafter red-team ledger` — record and gate attack evidence.
#[derive(clap::Args)]
pub struct Args {
    /// Markdown table instead of JSON.
    #[arg(long, global = true)]
    format: Option<String>,

    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Add or reclassify a finding from the white-box phase.
    Add(AddArgs),
    /// Mark a finding BLOCKED with one of the allowed reasons.
    Block(BlockArgs),
    /// Exit 2 while a critical/high finding is unproven or proven by the wrong probe.
    Check,
}

#[derive(clap::Args)]
struct AddArgs {
    id: String,
    #[arg(long)]
    class: String,
    #[arg(long)]
    severity: String,
    #[arg(long)]
    status: Option<String>,
}

#[derive(clap::Args)]
struct BlockArgs {
    id: String,
    #[arg(long)]
    reason: String,
}

pub fn run(args: Args) -> anyhow::Result<()> {
    let path = path()?;
    let mut ledger = load(&path)?;
    match args.cmd {
        Cmd::Add(a) => {
            row::validate_add(&a.class, &a.severity, a.status.as_deref())?;
            let row = ledger.upsert(&a.id);
            row::classify(row, a.class, a.severity, a.status);
            save(&path, &ledger)?;
            cmd::emit(&ledger.document(PathBuf::from(".krafter").to_string_lossy().as_ref()));
        }
        Cmd::Block(a) => {
            row::allowed_reason(&a.reason)?;
            let row = ledger.upsert(&a.id);
            row.status = row::BLOCKED.to_string();
            row.excerpt = a.reason;
            save(&path, &ledger)?;
            cmd::emit(&ledger.document(".krafter"));
        }
        Cmd::Check => {
            let verdict = evaluate(&ledger);
            if args.format.as_deref() == Some("md") {
                println!("{}", markdown(&ledger));
            } else {
                cmd::emit(&verdict.document(&ledger));
            }
            if !verdict.ok {
                std::process::exit(2);
            }
        }
    }
    Ok(())
}

// The gate: a report may not carry a verdict while the tool cannot stand
// behind it. Exit 2 until every blocking row is resolved or blocked.

const COLUMNS: &str = "| id | class | severity | status | mechanism | evidence |";

struct Verdict {
    pub ok: bool,
    pub blocking: Vec<serde_json::Value>,
}

fn evaluate(ledger: &Ledger) -> Verdict {
    let blocking: Vec<serde_json::Value> = ledger.rows.iter().filter_map(blocking_reason).collect();
    Verdict {
        ok: blocking.is_empty(),
        blocking,
    }
}

impl Verdict {
    pub fn document(&self, ledger: &Ledger) -> serde_json::Value {
        serde_json::json!({
            "tool": "ledger", "command": "check", "ok": self.ok,
            "blocking": self.blocking, "rows": ledger.rows,
        })
    }
}

// A critical/high row closes when its class's probe reaches a terminal verdict:
// PROVEN, COULD-NOT-REPRODUCE, or LIKELY where LIKELY is the class's ceiling (see
// SKILL.md: "each row ends PROVEN, COULD-NOT-REPRODUCE, or BLOCKED"). It stays open
// while NEEDS-DYNAMIC or INCONCLUSIVE, when a probe other than the class's own ran,
// or when LIKELY falls short of a class that can be PROVEN. A manual or unknown class
// has no probe: it stays open until `ledger block --reason manual-only`.
fn blocking_reason(row: &Row) -> Option<serde_json::Value> {
    if !row.gates() || row.status == row::BLOCKED {
        return None;
    }
    let class = row.class.as_deref().unwrap_or_default();
    let Some(entry) = crate::cmd::attack::lookup(class) else {
        return Some(blocking(
            row,
            &format!("class '{class}' is not in the attack table"),
        ));
    };
    if entry.probe == crate::cmd::attack::MANUAL {
        return Some(blocking(
            row,
            &format!(
                "class '{class}' has no probe: run `{}`, then `ledger block {} --reason manual-only`",
                entry.command, row.id
            ),
        ));
    }
    if row.status == row::NEEDS_DYNAMIC || row.status == row::INCONCLUSIVE {
        return Some(blocking(
            row,
            &format!("critical/high finding is {}", row.status),
        ));
    }
    if row.mechanism != entry.probe {
        return Some(blocking(
            row,
            &format!(
                "class '{class}' must be proven with `{}`, not `{}`",
                entry.probe, row.mechanism
            ),
        ));
    }
    if row.status == row::LIKELY && entry.ceiling != row::LIKELY {
        return Some(blocking(
            row,
            &format!("class '{class}' can be PROVEN; LIKELY is not enough (add a stronger oracle)"),
        ));
    }
    None
}

fn blocking(row: &Row, why: &str) -> serde_json::Value {
    serde_json::json!({"id": row.id, "why": why})
}

fn markdown(ledger: &Ledger) -> String {
    let mut out = String::new();
    out.push_str(COLUMNS);
    out.push_str("\n|---|---|---|---|---|---|\n");
    for row in &ledger.rows {
        out.push_str(&format!(
            "| `{}` | {} | {} | {} | {} | {} |\n",
            row.id,
            row.class.as_deref().unwrap_or("-"),
            row.severity.as_deref().unwrap_or("-"),
            row.status,
            row.mechanism,
            row.excerpt.replace('|', "\\|"),
        ));
    }
    let verdict = evaluate(ledger);
    out.push_str(if verdict.ok {
        "\nLedger check: PASS\n"
    } else {
        "\nLedger check: FAIL\n"
    });
    out
}

// The ledger's read/write entry points used outside the command: the planner's
// status map, and the row a probe appends its evidence to.

/// Finding id to status, for the planner. An unreadable ledger is empty.
pub(crate) fn statuses() -> std::collections::BTreeMap<String, String> {
    let Ok(path) = path() else {
        return Default::default();
    };
    match load(&path) {
        Ok(ledger) => ledger
            .rows
            .into_iter()
            .map(|row| (row.id, row.status))
            .collect(),
        Err(_) => Default::default(),
    }
}

/// Append one probe's evidence to the ledger row named by `--finding`.
pub fn record_probe(id: &str, doc: &serde_json::Value) -> anyhow::Result<()> {
    let path = path()?;
    let mut ledger = load(&path)?;
    let row = ledger.upsert(id);
    let status = row::status_from_document(doc);
    let mechanism = row::mechanism_from_document(doc);
    if row::keeps_evidence(row, status, mechanism) {
        eprintln!(
            "krafter: ledger: {id} keeps its {} by `{}`; a {status} by `{mechanism}` does not replace it",
            row.status, row.mechanism
        );
        return Ok(());
    }
    row.status = status.to_string();
    row.mechanism = mechanism.to_string();
    row.excerpt = row::excerpt(doc);
    save(&path, &ledger)
}

// The ledger file: sorted rows, written through a temporary file and rename so
// an interrupted run cannot truncate the record.

const SCHEMA: &str = "krafter.red-team.ledger/v1";
const DIR: &str = ".krafter";
const FILE: &str = "redteam-ledger.json";

#[derive(Serialize, Deserialize, Default)]
struct Ledger {
    #[serde(default)]
    pub rows: Vec<Row>,
}

impl Ledger {
    pub fn upsert(&mut self, id: &str) -> &mut Row {
        if let Some(pos) = self.rows.iter().position(|r| r.id == id) {
            return &mut self.rows[pos];
        }
        self.rows.push(Row::new(id));
        self.rows.last_mut().expect("row just pushed")
    }

    pub fn document(&self, path: &str) -> serde_json::Value {
        serde_json::json!({
            "tool": "ledger", "path": path, "rows": self.rows,
        })
    }
}

fn path() -> Result<PathBuf> {
    Ok(PathBuf::from(DIR).join(FILE))
}

fn load(path: &Path) -> Result<Ledger> {
    if !path.exists() {
        return Ok(Ledger::default());
    }
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    if text.trim().is_empty() {
        return Ok(Ledger::default());
    }
    serde_json::from_str(&text).with_context(|| format!("parse {}", path.display()))
}

fn save(path: &Path, ledger: &Ledger) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut rows = ledger.rows.clone();
    rows.sort_by(|a, b| a.id.cmp(&b.id));
    let doc = serde_json::json!({"schema": SCHEMA, "rows": rows});
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&doc)? + "\n")?;
    std::fs::rename(&tmp, path).with_context(|| format!("write {}", path.display()))
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests;
