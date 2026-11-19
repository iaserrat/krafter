//! `krafter quality lint` — the repository's own linter, filtered to the lines
//! this change touched. Never installs anything: only linters this build has a
//! parser for are run, and a missing program is reported with its reason.

pub mod args;
mod detect;
mod parse;

#[cfg(test)]
mod tests;

pub use args::Args;

use crate::cmd::{self, Ctx};
use serde_json::json;

pub fn run(ctx: &Ctx) -> anyhow::Result<()> {
    let lines = ctx.scope.changed_lines(&ctx.repo, &ctx.base)?;
    let mut reported = Vec::new();
    let mut linters = Vec::new();
    for linter in detect::detect(&ctx.repo) {
        let outcome = detect::run(&linter, &ctx.repo);
        let (ran, code, reason) = match &outcome {
            Ok(output) => (true, output.status.code(), None),
            Err(e) => (false, None, Some(e.to_string())),
        };
        let mut diagnostics = Vec::new();
        if let Ok(output) = &outcome {
            let text = String::from_utf8_lossy(&output.stdout);
            for d in parse::parse(linter.name, &text) {
                if !parse::touched(&lines, &d.path, d.line) {
                    continue;
                }
                diagnostics.push(json!({
                    "id": repo::id::make('q', &d.rule, &d.path, "", d.line as u32),
                    "linter": linter.name,
                    "rule": d.rule,
                    "path": d.path,
                    "line": d.line,
                    "message": d.message,
                    "severity": d.severity,
                }));
            }
        }
        reported.extend(diagnostics.iter().cloned());
        linters.push(json!({
            "name": linter.name,
            "command": format!("{} {}", linter.program, linter.args.join(" ")),
            "ran": ran,
            "exit_code": code,
            "reason_if_skipped": reason,
            "diagnostics": diagnostics.len(),
        }));
    }
    cmd::emit(&json!({
        "command": "lint",
        "schema": "krafter.quality.lint/v1",
        "scope": ctx.scope.label(),
        "linters": linters,
        "diagnostics": reported,
        "changed_files": lines.len(),
    }));
    Ok(())
}
