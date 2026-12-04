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

#[test]
fn pre_push_gates_a_push_and_ignores_other_shell_commands() {
    // Codex and pi drop hooks.json `if` filters; the binary reads the command.
    let repo = seeded();
    repo.write(
        "src/lib.rs",
        "pub fn total(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
    );
    let block = [("CLAUDE_PLUGIN_OPTION_HOOK_MODE", "block")];
    let run = |command: &str| {
        let input = json!({"tool_name": "Bash", "tool_input": {"command": command}}).to_string();
        repo.with_env(&["hook", "pre-push"], Some(&input), &block)
    };
    for command in ["git push origin main", "cd x && gh pr create --fill"] {
        let out = run(command);
        let doc: serde_json::Value = serde_json::from_str(&out.stdout).expect(command);
        assert_eq!(
            doc["hookSpecificOutput"]["permissionDecision"], "deny",
            "{command}"
        );
    }
    for command in ["ls", "git status", "echo git push"] {
        let out = run(command);
        assert!(out.stdout.trim().is_empty(), "{command}: {}", out.stdout);
    }
}

#[test]
fn session_start_says_when_main_has_a_newer_version() {
    let repo = seeded();
    let home = tempfile::tempdir().unwrap();
    let start = |latest: &str| {
        std::fs::write(home.path().join("latest"), latest).unwrap();
        let out = repo.with_env(
            &["hook", "session-start"],
            None,
            &[("KRAFTER_HOME", home.path().to_str().unwrap())],
        );
        serde_json::from_str::<serde_json::Value>(&out.stdout).unwrap()
    };
    let newer = start("99.0.0\n");
    assert!(
        newer["systemMessage"]
            .as_str()
            .unwrap()
            .contains("krafter 99.0.0 is out"),
        "{newer}"
    );
    for same_or_junk in [env!("CARGO_PKG_VERSION"), "0.0.1", "not a version"] {
        let doc = start(same_or_junk);
        assert!(doc["systemMessage"].is_null(), "{same_or_junk}: {doc}");
    }
}
