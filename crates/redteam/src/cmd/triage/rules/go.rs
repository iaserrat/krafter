//! Go rules: entry points, guards, sinks and exposures.

use super::GO;
use super::{Kind, Language, Rule};

pub(super) const LANGUAGE: Language = Language {
    name: GO,
    exts: &["go"],
    rules: &[
        Rule {
            kind: Kind::Route,
            framework: "gin|echo",
            pattern: r#"\.(GET|POST|PUT|PATCH|DELETE)\(\s*"([^"]*)"#,
            route_group: Some(2),
            method_group: Some(1),
            file_suffix: None,
        },
        Rule {
            kind: Kind::Route,
            framework: "net/http",
            pattern: r#"HandleFunc\(\s*"([^"]*)"#,
            route_group: Some(1),
            method_group: None,
            file_suffix: None,
        },
        Rule {
            kind: Kind::Guard,
            framework: "gin|echo",
            pattern: r#"AuthMiddleware|RequireAuth|\.Use\("#,
            route_group: None,
            method_group: None,
            file_suffix: None,
        },
        Rule {
            kind: Kind::Sink,
            framework: "go",
            pattern: r#"db\.Query|db\.Exec|exec\.Command|os\.Open|http\.Get\("#,
            route_group: None,
            method_group: None,
            file_suffix: None,
        },
    ],
};
