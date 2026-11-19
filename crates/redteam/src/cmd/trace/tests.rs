use super::classify::{called_names, control};
use super::parse::{Entry, block};

#[test]
fn an_entry_is_path_and_line() {
    let entry = Entry::parse("src/api.rs:12").unwrap();
    assert_eq!((entry.path.as_str(), entry.line), ("src/api.rs", 12));
    assert!(Entry::parse("src/api.rs").is_err());
}

#[test]
fn the_block_is_the_enclosing_function() {
    let text = "fn first() {\n  one();\n}\n\nfn second() {\n  two();\n}\n";
    let lines: Vec<&str> = text.lines().collect();
    // Open line and the closing brace, which the body excludes.
    let span = block(&lines, 6).expect("block");
    assert_eq!((span.start, span.end), (4, 6));
}

#[test]
fn controls_are_named_by_what_they_do() {
    assert_eq!(control("if !can_access(user) {"), Some("ownership"));
    assert_eq!(control("let parsed = validate(input);"), Some("validation"));
    assert_eq!(control("db.query(sql)"), None);
}

#[test]
fn calls_are_the_callee_names_only() {
    assert_eq!(called_names("let x = fetch(user_id);"), vec!["fetch"]);
    assert!(called_names("if (x) {").is_empty());
}
