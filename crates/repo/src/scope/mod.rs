//! What counts as "the change": a working tree with uncommitted work, the
//! index, a branch, one commit, a range, a path filter, a session, or a PR.
//! Every group that measures a change resolves it here, so a probe and a metric
//! see the same files, and both sides of every comparison are named.

mod files;
mod hunks;
mod parse;
mod sides;

#[cfg(test)]
mod tests;

/// Renames are paired at 50% similarity, so a moved function is one row.
pub(crate) const RENAME_SIMILARITY: &str = "-M50%";
/// git's empty tree: the before side of a root commit, so `commit:<root>` lists
/// every file as added instead of failing on `rev^`.
pub(crate) const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
/// Local refs a fetched PR head is kept under.
pub(crate) const PR_REF: &str = "refs/krafter/pr";

#[derive(Debug, Clone, PartialEq)]
pub enum Scope {
    Worktree,
    Staged,
    Branch,
    Session,
    Commit(String),
    Range(String, String),
    Paths(Vec<String>),
    Pr(u32),
}
