//! The ledger's read/write entry points used outside the command: the planner's
//! status map, and the row a probe appends its evidence to.

use super::{row, store};

/// Finding id to status, for the planner. An unreadable ledger is empty.
pub(crate) fn statuses() -> std::collections::BTreeMap<String, String> {
    let Ok(path) = store::path() else {
        return Default::default();
    };
    match store::load(&path) {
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
    let path = store::path()?;
    let mut ledger = store::load(&path)?;
    let row = ledger.upsert(id);
    row.status = row::status_from_document(doc).to_string();
    row.mechanism = row::mechanism_from_document(doc).to_string();
    row.excerpt = row::excerpt(doc);
    store::save(&path, &ledger)
}
