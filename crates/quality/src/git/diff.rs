//! Files the branch changed relative to base, minus pure deletions.

use anyhow::Result;
use repo::ChangedFile;
use std::path::Path;

/// Changed paths on `base...HEAD` with rename pairing; deletions dropped.
pub fn changed_files(repo: &Path, base: &str) -> Result<Vec<ChangedFile>> {
    let mut changed = repo::changed_files(repo, base)?;
    changed.retain(|c| !c.new.is_empty());
    Ok(changed)
}

/// Just the HEAD-side paths (for set membership: hotspot/coupling/assess).
pub fn changed_paths(repo: &Path, base: &str) -> Result<Vec<String>> {
    Ok(changed_files(repo, base)?
        .into_iter()
        .map(|c| c.new)
        .collect())
}
