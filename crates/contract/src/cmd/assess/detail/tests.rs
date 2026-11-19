use super::{Detail, classify};

#[test]
fn a_rust_parameter_rename_is_not_breaking_but_a_python_one_is() {
    let before = "pub fn add(total: i32, amount: i32) -> i32";
    let after = "pub fn add(total: i32, delta: i32) -> i32";
    assert_eq!(classify(before, after, "rust"), Detail::ParamRenamed);
    assert!(!Detail::ParamRenamed.breaking("rust"));
    assert!(Detail::ParamRenamed.breaking("python"));
}

#[test]
fn optional_additions_pass_and_required_ones_break() {
    assert_eq!(
        classify(
            "pub fn f(a: i32)",
            "pub fn f(a: i32, b: Option<u8>)",
            "rust"
        ),
        Detail::ParamAddedOptional
    );
    assert_eq!(
        classify("pub fn f(a: i32)", "pub fn f(a: i32, b: u8)", "rust"),
        Detail::ParamAddedRequired
    );
    assert_eq!(
        classify(
            "fn f(a: string)",
            "fn f(a: string, b?: number)",
            "typescript"
        ),
        Detail::ParamAddedOptional
    );
}

#[test]
fn return_generic_and_async_changes_are_named() {
    assert_eq!(
        classify("pub fn f() -> i32", "pub fn f() -> i64", "rust"),
        Detail::ReturnChanged
    );
    assert_eq!(
        classify("pub fn f<T: A>(t: T)", "pub fn f<T: B>(t: T)", "rust"),
        Detail::GenericChanged
    );
    assert_eq!(
        classify("pub fn f()", "pub async fn f()", "rust"),
        Detail::AsyncChanged
    );
    assert_eq!(
        classify("pub fn f(a: i32)", "pub fn f(a: i32)", "rust"),
        Detail::BodyOnly
    );
}

#[test]
fn widening_and_narrowing_split_on_the_dynamic_type() {
    assert_eq!(
        classify("def f(a: int)", "def f(a: Any)", "python"),
        Detail::ParamTypeWidened
    );
    assert_eq!(
        classify("def f(a: Any)", "def f(a: int)", "python"),
        Detail::ParamTypeNarrowed
    );
}
