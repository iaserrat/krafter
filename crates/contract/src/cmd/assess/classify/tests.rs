use super::rename::{distance, similar};

#[test]
fn an_unrelated_removal_and_addition_are_not_a_rename() {
    assert!(!similar("gone", "added"));
    assert!(similar("add", "add_one"));
    assert!(similar("get_user", "get_users"));
    assert_eq!(distance("add", "add_one"), 4);
}
