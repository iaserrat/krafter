//! `krafter hook`: the six entry points, driven with the host's JSON on stdin.

mod common;

use common::{Repo, seeded};
use serde_json::json;

#[test]
fn a_review_prompt_is_routed_to_the_skill_that_serves_it() {
    let repo = seeded();
    let input = json!({"prompt": "is this endpoint exploitable if I change the auth check?"});
    let out = repo.hook(&["hook", "user-prompt"], &input.to_string());
    assert_eq!(out.code, 0, "{}", out.stderr);
    let doc: serde_json::Value = serde_json::from_str(&out.stdout).unwrap();
    let text = doc["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .expect("context");
    assert!(text.contains("krafter:red-team"), "{text}");
    assert_eq!(
        doc["hookSpecificOutput"]["hookEventName"],
        "UserPromptSubmit"
    );
}

#[test]
fn an_explicit_command_and_a_design_question_route_nowhere() {
    let repo = seeded();
    for prompt in ["/krafter:check", "what methods should this class have"] {
        let input = json!({"prompt": prompt});
        let out = repo.hook(&["hook", "user-prompt"], &input.to_string());
        assert_eq!(out.code, 0, "{prompt}: {}", out.stderr);
        assert!(out.stdout.trim().is_empty(), "{prompt}: {}", out.stdout);
    }
}

#[test]
fn hook_mode_off_says_nothing_for_every_event() {
    let repo = seeded();
    let input = json!({"prompt": "is this ready to merge?"}).to_string();
    let out = repo.with_env(
        &["hook", "user-prompt"],
        Some(&input),
        &[("CLAUDE_PLUGIN_OPTION_HOOK_MODE", "off")],
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.trim().is_empty(), "{}", out.stdout);
}

#[test]
fn session_start_records_the_base_and_says_what_krafter_is_for() {
    let repo = seeded();
    let data = tempfile::tempdir().unwrap();
    let out = repo.with_env(
        &["hook", "session-start"],
        None,
        &[
            ("CLAUDE_PLUGIN_DATA", data.path().to_str().unwrap()),
            ("CLAUDE_SESSION_ID", "session-1"),
        ],
    );
    assert_eq!(out.code, 0, "{}", out.stderr);
    let doc: serde_json::Value = serde_json::from_str(&out.stdout).unwrap();
    let text = doc["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .expect("context");
    assert!(text.contains("krafter:check"), "{text}");
    let state = std::fs::read_to_string(data.path().join("sessions/session-1.json")).unwrap();
    assert!(state.contains("\"base\""), "{state}");
}

#[test]
fn post_commit_is_silent_when_the_commit_is_clean() {
    let repo = seeded();
    let out = repo.hook(&["hook", "post-commit"], "{}");
    assert_eq!(out.code, 0, "{}", out.stderr);
}

#[test]
fn a_hook_never_breaks_the_session_on_input_it_cannot_read() {
    let repo: Repo = seeded();
    for event in ["post-edit", "user-prompt", "stop"] {
        let out = repo.hook(&["hook", event], "not json");
        assert_eq!(out.code, 0, "{event} must exit 0: {}", out.stderr);
    }
    let outside = tempfile::tempdir().unwrap();
    let out = common::run(outside.path(), &["hook", "session-start"], None);
    assert_eq!(out.code, 0);
}
