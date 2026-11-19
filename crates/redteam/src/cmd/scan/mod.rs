//! `krafter red-team scan` — code-level vulnerability patterns on the change,
//! with function-local reachability. No network, no guessing: a sink without a
//! reachable input is reported as nothing.

mod args;
mod collect;
mod file;
mod report;
pub mod rules;
mod taint;

#[cfg(test)]
mod tests;

pub use args::Args;
pub(crate) use collect::collect;

pub(crate) use report::Finding;

const SEVERITY_ORDER: &[&str] = &["critical", "high", "medium", "low"];

pub fn run(args: Args, ctx: &repo::Ctx) -> anyhow::Result<()> {
    let scope = &ctx.scope;
    let min_rank = rank(args.min_severity.as_deref().unwrap_or("low"));
    let classes: Option<Vec<String>> = args.class.as_ref().map(|raw| {
        raw.split(',')
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty())
            .collect()
    });
    let (findings, unmeasured) = collect(ctx, scope, min_rank, classes.as_deref())?;
    eprintln!(
        "krafter: scan: {} finding(s) in scope {}",
        findings.len(),
        scope.label()
    );
    report::emit(scope, &ctx.base, &findings, &unmeasured);
    Ok(())
}

fn line_of(text: &str, idx: usize) -> u32 {
    text.as_bytes()[..idx]
        .iter()
        .filter(|b| **b == b'\n')
        .count() as u32
        + 1
}

pub(crate) fn rank(severity: &str) -> usize {
    SEVERITY_ORDER
        .iter()
        .position(|s| s.eq_ignore_ascii_case(severity))
        .unwrap_or(SEVERITY_ORDER.len() - 1)
}

fn looks_like_code(path: &str) -> bool {
    crate::cmd::exts::UNSUPPORTED_CODE_EXTS
        .iter()
        .any(|ext| path.ends_with(&format!(".{ext}")))
}
