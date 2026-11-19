//! Rust rules: entry points, guards, sinks and exposures.

use super::RUST;
use super::{Kind, Language, Rule};

pub(super) const LANGUAGE: Language = Language {
    name: RUST,
    exts: &["rs"],
    rules: &[
        Rule {
            kind: Kind::Route,
            framework: "axum",
            pattern: r#"\.route\(\s*"([^"]*)"\s*,\s*(get|post|put|patch|delete|any)\("#,
            route_group: Some(1),
            method_group: Some(2),
            file_suffix: None,
        },
        Rule {
            kind: Kind::Route,
            framework: "actix",
            pattern: r#"#\[(get|post|put|patch|delete|any)\("([^"]*)""#,
            route_group: Some(2),
            method_group: Some(1),
            file_suffix: None,
        },
        Rule {
            kind: Kind::Guard,
            framework: "rust",
            pattern: r#"middleware::from_fn|\.layer\(|AuthUser|RequireAuth"#,
            route_group: None,
            method_group: None,
            file_suffix: None,
        },
        Rule {
            kind: Kind::Sink,
            framework: "rust",
            pattern: r#"Command::new\(|std::fs::|sqlx::query|diesel::sql_query"#,
            route_group: None,
            method_group: None,
            file_suffix: None,
        },
    ],
};
