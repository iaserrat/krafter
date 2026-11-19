//! `post-edit`: what one edited file newly broke, in at most five lines.

use super::MAX_FINDINGS;
use super::io::{context, mode, repo_ctx};
use anyhow::Result;
use serde_json::Value;

pub(super) fn post_edit(input: &Value) -> Result<Option<Value>> {
    if mode() == "off" {
        return Ok(None);
    }
    let Some(path) = input["tool_input"]["file_path"].as_str() else {
        return Ok(None);
    };
    let Some(ctx) = repo_ctx() else {
        return Ok(None);
    };
    let rel = relative(&ctx.repo, path);
    let mut lines: Vec<String> = Vec::new();

    for candidate in contract::file_candidates(&ctx, &rel).unwrap_or_default() {
        if candidate.accepted || !candidate.breaking {
            continue;
        }
        lines.push(format!(
            "{}:{} {} public {} ({}). Keep it with a deprecation, or accept the break with `krafter accept {}`. /krafter:contract for the full review.",
            rel,
            candidate.line,
            if candidate.reason.code() == "REMOVED" { "removed" } else { "changed" },
            candidate.symbol,
            candidate.reason.code(),
            candidate.id,
        ));
    }

    if let Ok(calibration) = quality::calibration::load_or_build(&ctx) {
        for regression in quality::file_regressions(&ctx, &rel, &calibration) {
            lines.push(format!(
                "{}:{} `{}` cognitive complexity {:.0} → {:.0}, above the repo p95 ({:.0}th percentile). /krafter:quality for the ranking.",
                regression.path,
                regression.line,
                regression.function,
                regression.before,
                regression.after,
                regression.percentile,
            ));
        }
    }

    for change in redteam::file_surface(&ctx.repo, &rel) {
        if !matches!(change.class, "entry_point" | "sink") {
            continue;
        }
        lines.push(format!(
            "{}:{} new {} (`{}`). /krafter:red-team before this is pushed.",
            change.path, change.line, change.class, change.detail
        ));
    }

    let fresh = fresh_findings(&ctx, &lines);
    if fresh.is_empty() {
        return Ok(None);
    }
    Ok(Some(context("post-edit", &fresh.join("\n"))))
}

/// Drop findings this session already reported, and cap the list.
fn fresh_findings(_ctx: &repo::Ctx, lines: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for line in lines {
        // The id or file:line is the identity of a reported finding.
        let key = line.split_whitespace().next().unwrap_or(line);
        if repo::session::load().reported.contains(key) {
            continue;
        }
        if out.len() == MAX_FINDINGS {
            out.push("- and more; run /krafter:check".to_string());
            break;
        }
        out.push(format!("- {line}"));
    }
    for line in &out {
        if let Some(key) = line.trim_start_matches("- ").split_whitespace().next() {
            let mut state = repo::session::load();
            state.reported.insert(key.to_string());
            let _ = repo::session::save(&state);
        }
    }
    out
}

/// Repo-relative path of a host-reported absolute path.
fn relative(repo: &std::path::Path, path: &str) -> String {
    std::path::Path::new(path)
        .strip_prefix(repo)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| path.trim_start_matches("./").to_string())
}
