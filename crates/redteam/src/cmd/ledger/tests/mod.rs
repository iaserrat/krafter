//! Ledger rows, gates and block reasons.

mod evidence;
mod gates;

use super::check;
use super::row::{self, Row};
use super::store::Ledger;

fn row(id: &str, class: &str, severity: &str, status: &str, mechanism: &str) -> Row {
    let mut r = Ledger::default().upsert(id).clone();
    r.class = Some(class.into());
    r.severity = Some(severity.into());
    r.status = status.into();
    r.mechanism = mechanism.into();
    r
}

fn ledger(rows: Vec<Row>) -> Ledger {
    Ledger { rows }
}
