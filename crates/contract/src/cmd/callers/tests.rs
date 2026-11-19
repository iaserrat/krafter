use super::sites::{declares_symbol, imports_name, kind_of, mentions};

#[test]
fn a_mention_is_a_whole_identifier() {
    assert!(mentions("let t = add(1, 2);", "add"));
    assert!(mentions("pub fn add(a: i32) -> i32 {", "add"));
    assert!(!mentions("let x = address;", "add"));
    assert!(!mentions("subtotal(1)", "total"));
}

#[test]
fn kinds_follow_the_line_shape() {
    assert_eq!(kind_of("use crate::api::add;", "add"), "import");
    assert_eq!(kind_of("    let x = add(1, 2);", "add"), "call");
    assert_eq!(kind_of("impl add for Sum {}", "add"), "impl");
}

#[test]
fn resolution_needs_an_import_or_the_declaration() {
    assert!(imports_name("use crate::api::add;", "add"));
    assert!(declares_symbol("pub fn add(a: i32) {}", "add"));
    assert!(!imports_name("// add things here", "add"));
}
