//! The change's scan without the printing: findings, ids, accepted flags.

use super::file::scan_file;
use super::looks_like_code;
use super::report::Finding;
use super::rules::{self, lang_for};

/// The scanner's work without the printing: used by `run` and by `plan`.
pub(crate) fn collect(
    ctx: &repo::Ctx,
    scope: &repo::Scope,
    min_rank: usize,
    classes: Option<&[String]>,
) -> anyhow::Result<(Vec<Finding>, Vec<String>)> {
    let files = scope.changed_files(&ctx.repo, &ctx.base)?;
    let paths: Vec<String> = files
        .iter()
        .filter(|f| !f.new.is_empty())
        .map(|f| f.new.clone())
        .collect();
    let mut findings: Vec<Finding> = Vec::new();
    let mut unmeasured: Vec<String> = Vec::new();
    for path in &paths {
        if rules::is_test_path(path) || rules::is_generated_path(path) {
            continue;
        }
        let Some(lang) = lang_for(path) else {
            if looks_like_code(path) {
                unmeasured.push(path.clone());
            }
            continue;
        };
        let Some(bytes) = repo::source::read_source(&ctx.repo.join(path)) else {
            unmeasured.push(path.clone());
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        findings.extend(scan_file(path, &text, lang, min_rank, classes));
    }
    findings.sort_by(|a, b| {
        (a.path.as_str(), a.line, a.rule.class).cmp(&(b.path.as_str(), b.line, b.rule.class))
    });
    let accepted = repo::accepted::ids(&ctx.repo);
    identify(&mut findings, &accepted);
    Ok((findings, unmeasured))
}

/// Assign ids in the file's own line order, so two sinks of one class in one
/// file stay distinct without a line number in the hash.
fn identify(findings: &mut [Finding], accepted: &std::collections::BTreeSet<String>) {
    let mut seen: std::collections::BTreeMap<(String, String), u32> = Default::default();
    for f in findings.iter_mut() {
        let symbol = f.symbol.clone();
        let n = seen
            .entry((f.rule.class.to_string(), symbol.clone()))
            .or_insert(0);
        f.id = repo::id::make('r', f.rule.class, &f.path, &symbol, *n);
        f.accepted = accepted.contains(&f.id);
        *n += 1;
    }
}
