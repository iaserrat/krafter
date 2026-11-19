//! What `ledger add` and `ledger block` accept: known severities and statuses,
//! and the only honest reasons to stop chasing a finding.

use super::{BLOCK_REASONS, SEVERITIES, STATUSES};

pub fn validate(class: &str, severity: &str, status: &str) -> anyhow::Result<()> {
    if !SEVERITIES.contains(&severity) {
        anyhow::bail!(
            "unknown severity '{severity}' (use {})",
            SEVERITIES.join("|")
        );
    }
    if !STATUSES.contains(&status) {
        anyhow::bail!("unknown status '{status}' (use {})", STATUSES.join("|"));
    }
    if class.trim().is_empty() {
        anyhow::bail!("--class must name the attack class");
    }
    Ok(())
}

pub fn allowed_reason(reason: &str) -> anyhow::Result<()> {
    if BLOCK_REASONS.contains(&reason) {
        return Ok(());
    }
    anyhow::bail!(
        "reason '{reason}' is not legitimate (use {})",
        BLOCK_REASONS.join("|")
    );
}
