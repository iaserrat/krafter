#[test]
fn rust_and_go_sinks() {
    // Rust input arrives as an extractor parameter, not an assignment.
    let rs = "async fn f(Query(q): Query<Filter>) -> String {\n    sqlx::query(&format!(\"select * from t where id = {}\", q.id)).await\n}\n";
    let found = crate::cmd::scan::file::run_file("src/db.rs", rs);
    assert!(
        found.iter().any(|f| f.rule.class == "sql_injection"),
        "{:?}",
        found
            .iter()
            .map(|f| (f.rule.class, f.line))
            .collect::<Vec<_>>()
    );

    let go = "id := r.URL.Query().Get(\"id\")\ndb.QueryRow(\"select * from t where id = \" + id)\n";
    let found = crate::cmd::scan::file::run_file("main.go", go);
    assert!(
        found.iter().any(|f| f.rule.class == "sql_injection"),
        "{:?}",
        found
            .iter()
            .map(|f| (f.rule.class, f.line))
            .collect::<Vec<_>>()
    );
}

#[test]
fn every_rule_names_a_probe_and_a_cwe() {
    for lang in crate::cmd::scan::rules::LANGS {
        for rule in lang.rules() {
            assert!(rule.cwe.starts_with("CWE-"), "{} has no CWE", rule.class);
            assert!(!rule.probe.is_empty(), "{} has no probe", rule.class);
            assert!(
                ["critical", "high", "medium", "low"].contains(&rule.severity),
                "{} has a bad severity",
                rule.class
            );
        }
    }
}

#[test]
fn rust_extractor_binds_input_into_a_flow() {
    let src = r#"pub async fn by_id(Query(q): Query<Filter>, pool: PgPool) -> String {
    let sql = format!("select * from records where id = '{}'", q.id);
    sqlx::query(&sql).fetch_all(&pool).await
}"#;
    let lines: Vec<&str> = src.lines().collect();
    let bound =
        crate::cmd::scan::taint::bindings(crate::cmd::scan::rules::Family::Rs, &lines, 0, 2);
    let found = crate::cmd::scan::file::run_file("src/api.rs", src);
    assert!(
        found.iter().any(|f| f.rule.class == "sql_injection"),
        "bindings={bound:?} findings={:?}",
        found
            .iter()
            .map(|f| (f.rule.class, f.line, f.via.clone()))
            .collect::<Vec<_>>()
    );
}

#[test]
fn every_rule_pattern_compiles() {
    // A raw string that lost its closing `#` still compiles as Rust; it only
    // fails when the regex is built, at runtime, in production.
    for lang in crate::cmd::scan::rules::LANGS {
        for rule in lang.rules() {
            regex::Regex::new(rule.sink)
                .unwrap_or_else(|e| panic!("{} sink does not compile: {e}", rule.class));
            if !rule.safe.is_empty() {
                regex::Regex::new(rule.safe)
                    .unwrap_or_else(|e| panic!("{} safe does not compile: {e}", rule.class));
            }
        }
    }
}
