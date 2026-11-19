use super::parse::cargo::clippy;
use super::parse::node::eslint;
use super::parse::touched;
use std::collections::BTreeMap;

#[test]
fn clippy_diagnostics_come_from_compiler_messages() {
    let text = r#"{"reason":"compiler-message","message":{"level":"warning","code":{"code":"clippy::needless_return"},"message":"unneeded return","spans":[{"file_name":"src/a.rs","line_start":7}]}}
{"reason":"build-finished","success":true}"#;
    let found = clippy(text);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].rule, "clippy::needless_return");
    assert_eq!(found[0].path, "src/a.rs");
    assert_eq!(found[0].line, 7);
}

#[test]
fn eslint_maps_every_message_with_its_severity() {
    let text = r#"[{"filePath":"/repo/web/app.ts","messages":[{"ruleId":"no-any","line":3,"message":"no","severity":2}]}]"#;
    let found = eslint(text);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, "error");
}

#[test]
fn only_touched_lines_are_kept_and_absolute_paths_are_matched() {
    let mut lines = BTreeMap::new();
    lines.insert("src/a.rs".to_string(), vec![7]);
    assert!(touched(&lines, "/repo/src/a.rs", 7));
    assert!(!touched(&lines, "/repo/src/a.rs", 8));
    assert!(!touched(&lines, "src/b.rs", 7));
}
