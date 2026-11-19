//! Files the branch changed relative to base, minus pure deletions.

use anyhow::Result;
use repo::{ChangedFile, Ctx};

/// Changed paths in the resolved scope with rename pairing; deletions dropped.
pub fn changed_files(ctx: &Ctx) -> Result<Vec<ChangedFile>> {
    let mut changed = ctx.scope.changed_files(&ctx.repo, &ctx.base)?;
    changed.retain(|c| !c.new.is_empty());
    Ok(changed)
}

/// Just the after-side paths (for set membership: hotspot/coupling/assess).
pub fn changed_paths(ctx: &Ctx) -> Result<Vec<String>> {
    Ok(changed_files(ctx)?.into_iter().map(|c| c.new).collect())
}
