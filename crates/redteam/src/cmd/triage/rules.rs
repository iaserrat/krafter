//! The static rules triage applies: one table, one regex per rule, no parser per
//! framework. A framework this table does not name lands in `unmeasured`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Route,
    Guard,
    Sink,
    Exposure,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Route => "entry_point",
            Self::Guard => "trust_boundary",
            Self::Sink => "sink",
            Self::Exposure => "data_exposure",
        }
    }
}

pub struct Rule {
    pub kind: Kind,
    pub framework: &'static str,
    pub pattern: &'static str,
    /// Capture group holding the route path (Route kind only).
    pub route_group: Option<usize>,
    /// Capture group holding the HTTP method; inferred from the match otherwise.
    pub method_group: Option<usize>,
    /// Only apply to files whose name ends with this.
    pub file_suffix: Option<&'static str>,
}

pub(super) const RUST: &str = "Rust";
pub(super) const JS: &str = "JavaScript";
pub(super) const PY: &str = "Python";
pub(super) const GO: &str = "Go";

pub struct Language {
    pub name: &'static str,
    pub exts: &'static [&'static str],
    pub rules: &'static [Rule],
}

/// Every language the triage table reads, one file each.
pub const LANGUAGES: &[Language] = &[
    RUST_LANGUAGE,
    JS_LANGUAGE,
    PY_LANGUAGE,
    GO_LANGUAGE,
    PHP_LANGUAGE,
];

/// A test file's routes are not the app's routes.
pub fn is_test_path(path: &str) -> bool {
    [
        "/tests/", "/test/", "_test.go", "tests.rs", ".test.js", ".test.ts", ".spec.js", ".spec.ts",
    ]
    .iter()
    .any(|needle| path.contains(needle))
}

pub fn language_for(path: &str) -> Option<&'static Language> {
    let ext = path.rsplit('.').next()?;
    LANGUAGES.iter().find(|l| l.exts.contains(&ext))
}

pub fn applies(rule: &Rule, path: &str) -> bool {
    rule.file_suffix.is_none_or(|s| path.ends_with(s))
}

// Go rules: entry points, guards, sinks and exposures.

const GO_LANGUAGE: Language = Language {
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

// JavaScript rules: entry points, guards, sinks and exposures.

const JS_LANGUAGE: Language = Language {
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

// Php rules: entry points, guards, sinks and exposures.

const PHP_LANGUAGE: Language = Language {
    name: "PHP",
    exts: &["php", "phtml"],
    rules: &[
        Rule {
            kind: Kind::Route,
            framework: "laravel",
            pattern: r#"Route::(get|post|put|patch|delete|any|match)\(\s*['"]([^'"]+)"#,
            route_group: Some(2),
            method_group: Some(1),
            file_suffix: None,
        },
        Rule {
            kind: Kind::Route,
            framework: "symfony",
            pattern: r#"#\[Route\(\s*['"]([^'"]+)"#,
            route_group: Some(1),
            method_group: None,
            file_suffix: None,
        },
        Rule {
            kind: Kind::Route,
            framework: "slim",
            pattern: r#"\$(?:app|router)->(get|post|put|patch|delete)\(\s*['"]([^'"]+)"#,
            route_group: Some(2),
            method_group: Some(1),
            file_suffix: None,
        },
        Rule {
            kind: Kind::Route,
            framework: "wordpress",
            pattern: r#"register_rest_route\(\s*['"]([^'"]+)['"]\s*,\s*['"]([^'"]+)"#,
            route_group: Some(2),
            method_group: None,
            file_suffix: None,
        },
        Rule {
            kind: Kind::Route,
            framework: "wordpress",
            pattern: r#"add_action\(\s*['"](wp_ajax_(?:nopriv_)?\w+)"#,
            route_group: Some(1),
            method_group: None,
            file_suffix: None,
        },
        Rule {
            kind: Kind::Guard,
            framework: "laravel|symfony",
            pattern: r#"->middleware\(|->authorize\(|current_user_can\(|is_user_logged_in\(|Gate::|@can\("#,
            route_group: None,
            method_group: None,
            file_suffix: None,
        },
        Rule {
            kind: Kind::Sink,
            framework: "php",
            pattern: r#"mysqli_query\(|->query\(|shell_exec\(|passthru\(|unserialize\(|eval\(|curl_init\(|\binclude\s*\("#,
            route_group: None,
            method_group: None,
            file_suffix: None,
        },
        Rule {
            kind: Kind::Exposure,
            framework: "php",
            pattern: r#"echo\s+\$|print\s+\$|json_encode\("#,
            route_group: None,
            method_group: None,
            file_suffix: None,
        },
    ],
};

// Python rules: entry points, guards, sinks and exposures.

const PY_LANGUAGE: Language = Language {
    name: PY,
    exts: &["py"],
    rules: &[
        Rule {
            kind: Kind::Route,
            framework: "fastapi",
            pattern: r#"@(?:app|router)\.(get|post|put|patch|delete)\(\s*["']([^"']*)"#,
            route_group: Some(2),
            method_group: Some(1),
            file_suffix: None,
        },
        Rule {
            kind: Kind::Route,
            framework: "flask",
            pattern: r#"@app\.route\(\s*["']([^"']*)"#,
            route_group: Some(1),
            method_group: None,
            file_suffix: None,
        },
        Rule {
            kind: Kind::Route,
            framework: "django",
            pattern: r#"\bpath\(\s*["']([^"']*)["']"#,
            route_group: Some(1),
            method_group: None,
            file_suffix: Some("urls.py"),
        },
        Rule {
            kind: Kind::Guard,
            framework: "python",
            pattern: r#"Depends\(|login_required|permission_required|IsAuthenticated|permission_classes"#,
            route_group: None,
            method_group: None,
            file_suffix: None,
        },
        Rule {
            kind: Kind::Sink,
            framework: "python",
            pattern: r#"\.execute\(|\.raw\(|subprocess\.|os\.system|render_template_string|eval\("#,
            route_group: None,
            method_group: None,
            file_suffix: None,
        },
        Rule {
            kind: Kind::Exposure,
            framework: "python",
            pattern: r#"JSONResponse\(|\.serializer|to_json\("#,
            route_group: None,
            method_group: None,
            file_suffix: None,
        },
    ],
};

// Rust rules: entry points, guards, sinks and exposures.

const RUST_LANGUAGE: Language = Language {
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
