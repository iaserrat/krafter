//! Stored identities: `$KRAFTER_HOME/redteam/profiles.toml`, one table per
//! profile name, the same shape `redteam.toml` reads. A login writes here; the
//! next run picks it up as `--profile <name>`.

use std::collections::BTreeMap;
use std::path::PathBuf;

const FILE: &str = "profiles.toml";

fn path() -> anyhow::Result<PathBuf> {
    let home = std::env::var_os("KRAFTER_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".krafter")))
        .ok_or_else(|| anyhow::anyhow!("no KRAFTER_HOME or HOME: cannot store a profile"))?;
    Ok(home.join("redteam").join(FILE))
}

/// Write (or replace) one profile, keeping the others.
pub fn store(name: &str, headers: &BTreeMap<String, String>) -> anyhow::Result<PathBuf> {
    let path = path()?;
    let mut table: toml::Table = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or_default();
    let mut profile = toml::Table::new();
    for (header, value) in headers {
        profile.insert(header.clone(), toml::Value::String(value.clone()));
    }
    table.insert(name.to_string(), toml::Value::Table(profile));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, toml::to_string(&table)?)?;
    Ok(path)
}
