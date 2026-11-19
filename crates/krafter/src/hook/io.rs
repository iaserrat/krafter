//! The host protocol: mode, stdin event JSON, context envelope, truncation.

use super::{MAX_CONTEXT, MODE_ENV};
use serde_json::{Value, json};

/// off | context (default) | block.
pub(crate) fn mode() -> String {
    std::env::var(MODE_ENV)
        .unwrap_or_else(|_| "context".to_string())
        .to_lowercase()
}

pub(crate) fn read_input() -> Value {
    use std::io::Read;
    let mut text = String::new();
    let _ = std::io::stdin().read_to_string(&mut text);
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

pub(crate) fn event_name(event: &str) -> String {
    match event {
        "session-start" => "SessionStart",
        "user-prompt" => "UserPromptSubmit",
        "post-edit" => "PostToolUse",
        "pre-push" => "PreToolUse",
        other => other,
    }
    .to_string()
}

pub(crate) fn context(event: &str, text: &str) -> Value {
    json!({
        "hookSpecificOutput": {
            "hookEventName": event_name(event),
            "additionalContext": truncate(text, MAX_CONTEXT),
        }
    })
}

pub(crate) fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut out: String = text.chars().take(limit.saturating_sub(3)).collect();
    out.push_str(" …");
    out
}

pub(crate) fn repo_ctx() -> Option<repo::Ctx> {
    repo::Flags {
        repo: None,
        base: None,
        scope: None,
    }
    .resolve()
    .ok()
}
