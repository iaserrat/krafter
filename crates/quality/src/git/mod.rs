//! Git signals specific to quality: churn, and the branch's changed files with
//! deletions dropped (a removed file has no complexity to measure).

pub mod churn;
pub mod diff;

pub use churn::commit_counts;
pub use diff::{changed_files, changed_paths};
