//! Python rules: entry points, guards, sinks and exposures.

use super::PY;
use super::{Kind, Language, Rule};

pub(super) const LANGUAGE: Language = Language {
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
