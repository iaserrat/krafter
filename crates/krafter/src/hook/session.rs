//! `session-start` and `user-prompt`: the two events that happen before any
//! measurement.

use super::MAX_SESSION_CONTEXT;
use super::io::{context, mode, repo_ctx, truncate};
use crate::hook::router;
use anyhow::Result;
use serde_json::{Value, json};

pub(super) fn session_start() -> Result<Option<Value>> {
    repo::session::prune();
    let Some(ctx) = repo_ctx() else {
        return Ok(None);
    };
    let head = repo::git(&ctx.repo, &["rev-parse", "HEAD"])
        .unwrap_or_default()
        .trim()
        .to_string();
    if head.is_empty() {
        return Ok(None);
    }
    let mut state = repo::session::load();
    state.base = Some(head.clone());
    repo::session::save(&state)?;
    if quality::calibration::load_or_build(&ctx)
        .map(|c| c.commit != head)
        .unwrap_or(true)
    {
        quality::calibration::warm(ctx.repo.clone(), ctx.base.clone());
    }
    quality::calibration::prune_other(&ctx.repo);
    if mode() == "off" {
        return Ok(None);
    }
    let text = "krafter is installed. For \"ready to merge?\" use krafter:check; for complexity or \
duplication krafter:quality; for breaking API changes or semver krafter:contract; for security of \
new routes, auth or input handling krafter:red-team. krafter hooks will report measured problems \
after edits, commits and before pushes.";
    let mut doc = context("session-start", text);
    doc["hookSpecificOutput"]["additionalContext"] = json!(truncate(text, MAX_SESSION_CONTEXT));
    if let Some(notice) = update_notice() {
        doc["systemMessage"] = json!(notice);
    }
    Ok(Some(doc))
}

/// bin/krafter writes the version on main to this file, at most daily, offline-tolerant.
const LATEST_FILE: &str = "latest";

/// A notice when main has a newer version than this binary; None on any doubt.
fn update_notice() -> Option<String> {
    let latest = std::fs::read_to_string(repo::home()?.join(LATEST_FILE)).ok()?;
    let latest = latest.trim();
    let current = env!("CARGO_PKG_VERSION");
    let parse = |v: &str| {
        v.split('.')
            .map(|part| part.parse::<u64>().ok())
            .collect::<Option<Vec<u64>>>()
    };
    (parse(latest)? > parse(current)?).then(|| {
        format!("krafter {latest} is out (you have {current}). Update: curl -fsSL https://anomic.dev/krafter | sh")
    })
}

pub(super) fn user_prompt(input: &Value) -> Result<Option<Value>> {
    if mode() == "off" {
        return Ok(None);
    }
    // A subagent's prompt is not the operator's: report nothing, route nothing.
    if !input["agent_id"].is_null() {
        return Ok(None);
    }
    let Some(prompt) = input["prompt"].as_str() else {
        return Ok(None);
    };
    let Some(intent) = router::route(prompt) else {
        return Ok(None);
    };
    Ok(Some(context("user-prompt", &router::context(intent))))
}
