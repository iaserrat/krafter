use super::{enclosing, make};

#[test]
fn ids_ignore_line_moves_and_separate_occurrences() {
    let a = make('q', "NEW_FUNCTION", "src/a.rs", "f", 0);
    assert_eq!(a, make('q', "NEW_FUNCTION", "src/a.rs", "f", 0));
    assert_ne!(a, make('q', "NEW_FUNCTION", "src/a.rs", "f", 1));
    assert_ne!(a, make('q', "NEW_FUNCTION", "src/b.rs", "f", 0));
    assert_ne!(a, make('c', "NEW_FUNCTION", "src/a.rs", "f", 0));
    assert!(a.starts_with("q-") && a.len() == 12);
}

#[test]
fn enclosing_names_the_definition_above_the_hit() {
    let text = "fn outer() {\n    let x = 1;\n}\n\nimpl Thing {\n  pub fn inner(&self) {\n    sink();\n  }\n}\n";
    assert_eq!(enclosing(text, 2).unwrap(), "outer");
    assert_eq!(enclosing(text, 7).unwrap(), "inner");
    assert_eq!(enclosing("sink();\n", 1), None);
}
