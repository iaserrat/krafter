//! The labeled corpus: every line that must fire, and every safe-by-design
//! line that must not. Files live under `tests/` so a scan of this repo skips them.

use super::run_file;
use std::collections::BTreeSet;

const CORPUS: &[(&str, &str)] = &[
    (
        "api/app.py",
        include_str!("../../../tests/scan_corpus/api/app.py"),
    ),
    (
        "api/main.go",
        include_str!("../../../tests/scan_corpus/api/main.go"),
    ),
    (
        "src/lib.rs",
        include_str!("../../../tests/scan_corpus/src/lib.rs"),
    ),
    (
        "src/routes.js",
        include_str!("../../../tests/scan_corpus/src/routes.js"),
    ),
    (
        "src/store.js",
        include_str!("../../../tests/scan_corpus/src/store.js"),
    ),
    (
        "src/server.ts",
        include_str!("../../../tests/scan_corpus/src/server.ts"),
    ),
    (
        "web/Ctl.php",
        include_str!("../../../tests/scan_corpus/web/Ctl.php"),
    ),
    (
        "web/View.tsx",
        include_str!("../../../tests/scan_corpus/web/View.tsx"),
    ),
    (
        "web/page.php",
        include_str!("../../../tests/scan_corpus/web/page.php"),
    ),
];

/// (path, line, class) the scanner must report.
const FIRES: &[(&str, u32, &str)] = &[
    ("api/app.py", 9, "sql_injection"),
    ("api/app.py", 15, "command_injection"),
    ("api/app.py", 19, "sql_injection"),
    ("api/app.py", 33, "deserialization"),
    ("api/app.py", 38, "ssti"),
    ("api/app.py", 43, "command_injection"),
    ("api/main.go", 6, "sql_injection"),
    ("api/main.go", 12, "sql_injection"),
    ("api/main.go", 17, "command_injection"),
    ("api/main.go", 19, "path_traversal"),
    ("api/main.go", 24, "ssrf"),
    ("api/main.go", 35, "sql_injection"),
    ("api/main.go", 40, "sql_injection"),
    ("api/main.go", 45, "sql_injection"),
    ("src/lib.rs", 3, "sql_injection"),
    ("src/lib.rs", 7, "sql_injection"),
    ("src/lib.rs", 12, "command_injection"),
    ("src/routes.js", 5, "sql_injection"),
    ("src/routes.js", 11, "sql_injection"),
    ("src/routes.js", 16, "command_injection"),
    ("src/routes.js", 22, "path_traversal"),
    ("src/routes.js", 42, "sql_injection"),
    ("src/routes.js", 59, "open_redirect"),
    ("src/routes.js", 63, "mass_assignment"),
    ("src/routes.js", 63, "prototype_pollution"),
    ("src/routes.js", 68, "ssrf"),
    ("src/routes.js", 72, "jwt_no_verify"),
    ("src/routes.js", 73, "tls_no_verify"),
    ("src/routes.js", 74, "hardcoded_secret"),
    ("src/store.js", 7, "sql_injection"),
    ("src/store.js", 13, "sql_injection"),
    ("src/store.js", 14, "sql_injection"),
    ("src/store.js", 15, "sql_injection"),
    ("src/server.ts", 6, "sql_injection"),
    ("src/server.ts", 12, "path_traversal"),
    ("src/server.ts", 18, "command_injection"),
    ("web/Ctl.php", 6, "command_injection"),
    ("web/Ctl.php", 9, "mass_assignment"),
    ("web/Ctl.php", 10, "header_injection"),
    ("web/Ctl.php", 13, "weak_crypto"),
    ("web/View.tsx", 3, "code_injection"),
    ("web/View.tsx", 3, "xss"),
    ("web/page.php", 5, "sql_injection"),
    ("web/page.php", 11, "path_traversal"),
    ("web/page.php", 14, "sql_injection"),
    ("web/page.php", 17, "deserialization"),
];

/// (path, line, class) that is safe by design and must stay silent.
const SILENT: &[(&str, u32, &str)] = &[
    // A helper, not a route handler: its parameter is not request input.
    ("api/app.py", 22, "sql_injection"),
    // Guarded by is_safe_url before the request.
    ("api/app.py", 29, "ssrf"),
    // A literal query with no input.
    ("src/lib.rs", 17, "sql_injection"),
    // Guarded by a host allow-check before the fetch.
    ("src/routes.js", 30, "ssrf"),
    // path.basename strips directories.
    ("src/routes.js", 37, "path_traversal"),
    // `leaked` is bound in another handler.
    ("src/routes.js", 51, "command_injection"),
    // A helper whose parameter is not request input.
    ("src/routes.js", 55, "command_injection"),
    // `c` is a *gin.Context parameter: c.Query reads a request value, not a SQL sink.
    ("api/main.go", 29, "sql_injection"),
    // `.execute` in a file that imports no SQL client is not a SQL call.
    ("src/routes.js", 78, "sql_injection"),
    ("src/routes.js", 79, "sql_injection"),
    ("src/routes.js", 80, "sql_injection"),
    ("src/routes.js", 81, "sql_injection"),
    ("src/routes.js", 82, "sql_injection"),
    // escapeshellarg quotes the argument.
    ("web/page.php", 16, "command_injection"),
];

#[test]
fn corpus_findings_match_the_labels_exactly() {
    let mut extra = Vec::new();
    let mut missing = Vec::new();
    let mut fired_silent = Vec::new();
    for (path, text) in CORPUS {
        let found: BTreeSet<(u32, &str)> = run_file(path, text)
            .into_iter()
            .map(|f| (f.line, f.rule.class))
            .collect();
        let want: BTreeSet<(u32, &str)> = FIRES
            .iter()
            .filter(|(p, _, _)| p == path)
            .map(|(_, line, class)| (*line, *class))
            .collect();
        extra.extend(
            found
                .difference(&want)
                .map(|(l, c)| format!("{path}:{l} {c}")),
        );
        missing.extend(
            want.difference(&found)
                .map(|(l, c)| format!("{path}:{l} {c}")),
        );
        fired_silent.extend(
            SILENT
                .iter()
                .filter(|(p, l, c)| p == path && found.contains(&(*l, *c)))
                .map(|(_, l, c)| format!("{path}:{l} {c}")),
        );
    }
    assert!(
        extra.is_empty() && missing.is_empty() && fired_silent.is_empty(),
        "extra findings: {extra:#?}\nmissing findings: {missing:#?}\nsafe lines that fired: {fired_silent:#?}"
    );
}

#[test]
fn labels_are_consistent() {
    for label in SILENT {
        assert!(!FIRES.contains(label), "{label:?} is labeled both ways");
    }
    for (path, _, _) in FIRES.iter().chain(SILENT) {
        assert!(
            CORPUS.iter().any(|(p, _)| p == path),
            "{path} is not in the corpus"
        );
    }
}
