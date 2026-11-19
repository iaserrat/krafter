use super::Scope;
use super::hunks::parse_hunks;
use crate::Side;

#[test]
fn scope_values_parse_or_explain_what_is_missing() {
    assert_eq!(Scope::parse("worktree").unwrap(), Scope::Worktree);
    assert_eq!(Scope::parse("staged").unwrap(), Scope::Staged);
    assert_eq!(Scope::parse("session").unwrap(), Scope::Session);
    assert_eq!(Scope::parse("pr:12").unwrap(), Scope::Pr(12));
    assert_eq!(
        Scope::parse("commit:HEAD").unwrap(),
        Scope::Commit("HEAD".into())
    );
    assert_eq!(
        Scope::parse("range:main..feat").unwrap(),
        Scope::Range("main".into(), "feat".into())
    );
    assert_eq!(
        Scope::parse("paths:src,evals").unwrap(),
        Scope::Paths(vec!["src".into(), "evals".into()])
    );
    assert!(
        Scope::parse("pr:x")
            .unwrap_err()
            .to_string()
            .contains("pr:<number>")
    );
    assert!(Scope::parse("nonsense").is_err());
}

#[test]
fn each_scope_names_the_side_it_reads_after_the_change() {
    assert!(matches!(Scope::Worktree.after_side(), Side::Worktree));
    assert!(matches!(Scope::Session.after_side(), Side::Worktree));
    assert!(matches!(
        Scope::Paths(vec!["src".into()]).after_side(),
        Side::Worktree
    ));
    assert!(matches!(Scope::Staged.after_side(), Side::Index));
    assert!(matches!(Scope::Branch.after_side(), Side::Rev(r) if r == "HEAD"));
    assert!(matches!(Scope::Commit("abc".into()).after_side(), Side::Rev(r) if r == "abc"));
    assert!(
        matches!(Scope::Range("main".into(), "feat".into()).after_side(), Side::Rev(r) if r == "feat")
    );
    assert!(matches!(Scope::Pr(7).after_side(), Side::Rev(r) if r == "refs/krafter/pr/7"));
}

#[test]
fn hunks_give_the_after_side_lines_of_the_change() {
    let diff = "\
diff --git a/src/a.rs b/src/a.rs
--- a/src/a.rs
+++ b/src/a.rs
@@ -10,0 +11,2 @@ fn f() {
@@ -20 +22 @@
diff --git a/docs/b.md b/docs/b.md
--- a/docs/b.md
+++ /dev/null
@@ -1,3 +0,0 @@
";
    let lines = parse_hunks(diff);
    assert_eq!(lines.get("src/a.rs").unwrap(), &vec![11, 12, 22]);
    assert!(
        !lines.contains_key("docs/b.md"),
        "a deleted file has no after side"
    );
}
