//! The gate: a report may not carry a verdict while the tool cannot stand
//! behind it. Exit 2 until every blocking row is resolved or blocked.

use super::row::{self, Row};
use super::store::Ledger;

const COLUMNS: &str = "| id | class | severity | status | mechanism | evidence |";

pub struct Verdict {
    pub ok: bool,
    pub blocking: Vec<serde_json::Value>,
}

pub fn evaluate(ledger: &Ledger) -> Verdict {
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

fn blocking_reason(row: &Row) -> Option<serde_json::Value> {
    if row.gates() && row.status == row::NEEDS_DYNAMIC {
        return Some(blocking(row, "critical/high finding still NEEDS-DYNAMIC"));
    }
    if row.status == row::PROVEN
        && let Some(class) = row.class.as_deref()
        && let Some(required) = row::required_probe(class)
        && required != row.mechanism
    {
        return Some(blocking(
            row,
            &format!(
                "class '{class}' must be proven with `{required}`, not `{}`",
                row.mechanism
            ),
        ));
    }
    None
}

fn blocking(row: &Row, why: &str) -> serde_json::Value {
    serde_json::json!({"id": row.id, "why": why})
}

pub fn markdown(ledger: &Ledger) -> String {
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
