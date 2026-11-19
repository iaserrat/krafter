//! Php rules: entry points, guards, sinks and exposures.

use super::{Kind, Language, Rule};

pub(super) const LANGUAGE: Language = Language {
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
