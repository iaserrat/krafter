//! JavaScript rules: entry points, guards, sinks and exposures.

use super::JS;
use super::{Kind, Language, Rule};

pub(super) const LANGUAGE: Language = Language {
    name: JS,
    exts: &["js", "jsx", "ts", "tsx", "mjs", "cjs"],
    rules: &[
        Rule {
            kind: Kind::Route,
            framework: "express|fastify",
            pattern: r#"\b(?:app|router|server)\.(get|post|put|patch|delete|all)\(\s*["'`]([^"'`]+)"#,
            route_group: Some(2),
            method_group: Some(1),
            file_suffix: None,
        },
        Rule {
            kind: Kind::Route,
            framework: "next",
            pattern: r#"export\s+(?:async\s+)?function\s+(GET|POST|PUT|PATCH|DELETE)\b"#,
            route_group: None,
            method_group: Some(1),
            file_suffix: Some("route.ts"),
        },
        Rule {
            kind: Kind::Route,
            framework: "next",
            pattern: r#"export\s+(?:async\s+)?function\s+(GET|POST|PUT|PATCH|DELETE)\b"#,
            route_group: None,
            method_group: Some(1),
            file_suffix: Some("route.js"),
        },
        Rule {
            kind: Kind::Route,
            framework: "nestjs",
            pattern: r#"@(Get|Post|Put|Patch|Delete)\(\s*["']?([^"')\s]*)"#,
            route_group: Some(2),
            method_group: Some(1),
            file_suffix: None,
        },
        Rule {
            kind: Kind::Guard,
            framework: "express|nestjs",
            pattern: r#"requireAuth|isAuthenticated|authenticate|checkAuth|requireRole|UseGuards|verifyToken"#,
            route_group: None,
            method_group: None,
            file_suffix: None,
        },
        Rule {
            kind: Kind::Sink,
            framework: "node",
            pattern: r#"\.query\(|\.execute\(|exec\(|eval\(|readFile|writeFile|child_process|axios\.|fetch\("#,
            route_group: None,
            method_group: None,
            file_suffix: None,
        },
        Rule {
            kind: Kind::Exposure,
            framework: "node",
            pattern: r#"res\.send\(|res\.json\("#,
            route_group: None,
            method_group: None,
            file_suffix: None,
        },
    ],
};
