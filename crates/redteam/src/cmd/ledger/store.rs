//! The ledger file: sorted rows, written through a temporary file and rename so
//! an interrupted run cannot truncate the record.

use super::row::Row;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const SCHEMA: &str = "krafter.red-team.ledger/v1";
const DIR: &str = ".krafter";
const FILE: &str = "redteam-ledger.json";

#[derive(Serialize, Deserialize, Default)]
pub struct Ledger {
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

pub fn path() -> Result<PathBuf> {
    Ok(PathBuf::from(DIR).join(FILE))
}

pub fn load(path: &Path) -> Result<Ledger> {
    if !path.exists() {
        return Ok(Ledger::default());
    }
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    if text.trim().is_empty() {
        return Ok(Ledger::default());
    }
    serde_json::from_str(&text).with_context(|| format!("parse {}", path.display()))
}

pub fn save(path: &Path, ledger: &Ledger) -> Result<()> {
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

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
