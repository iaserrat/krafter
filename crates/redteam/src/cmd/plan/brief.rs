//! One numbered line per step, for a terminal rather than a document.

use super::Step;

/// One numbered line per step, for a terminal rather than a document.
pub(super) fn print_brief(steps: &[Step]) -> anyhow::Result<()> {
    for (n, step) in steps.iter().enumerate() {
        println!(
            "{}. [{}] {} {}:{} -> {}  (missing: {})",
            n + 1,
            step.severity,
            step.class,
            step.file,
            step.line,
            step.probe,
            if step.missing.is_empty() {
                "nothing".to_string()
            } else {
                step.missing.join(", ")
            }
        );
    }
    Ok(())
}
