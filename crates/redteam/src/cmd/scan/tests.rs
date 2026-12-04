//! The rule table over real code: what is caught, what is cleared.

use super::run_file;

pub(super) fn scan(path: &str, text: &str) -> Vec<serde_json::Value> {
    run_file(path, text)
        .into_iter()
        .map(|f| {
            serde_json::json!({
                "class": f.rule.class, "line": f.line, "severity": f.rule.severity,
                "cwe": f.rule.cwe, "confidence": f.confidence,
            })
        })
        .collect()
}

pub(super) fn classes(path: &str, text: &str) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = run_file(path, text)
        .into_iter()
        .map(|f| f.rule.class)
        .collect();
    out.sort();
    out.dedup();
    out
}

// The taint window per language: which declarations bind request input.

#[test]
fn js_destructuring_binds_input() {
    let src = "app.get('/x', (req, res) => {\n  const { id, role: r } = req.query;\n  db.query(`select * from t where id = ${id}`);\n});";
    assert_eq!(scan("src/a.js", src).len(), 1);
    // Without request input, the same shape is not a finding.
    let plain = "app.get('/x', (req, res) => {\n  const { id } = config;\n  db.query(`select * from t where id = ${id}`);\n});";
    assert!(scan("src/a.js", plain).is_empty());
}

#[test]
fn go_binder_and_fastapi_parameter_bind_input() {
    let go = "func h(c *gin.Context) {\n\tvar req Req\n\tc.ShouldBindJSON(&req)\n\tdb.Query(\"select * from t where id = \" + req.ID)\n}";
    assert_eq!(classes("main.go", go), vec!["sql_injection"]);

    let py = "@app.get(\"/items\")\ndef items(uid: str):\n    return db.execute(f\"select * from t where id = {uid}\")\n";
    assert_eq!(classes("api/x.py", py), vec!["sql_injection"]);

    // A helper that is not a route handler has no bound request input.
    let helper =
        "def helper(uid: str):\n    return db.execute(f\"select * from t where id = {uid}\")\n";
    assert!(scan("api/x.py", helper).is_empty());
}

#[test]
fn rust_extractor_variants_are_all_bound() {
    let named = "async fn f(q: Query<Filter>) -> String {\n    sqlx::query(&format!(\"{}\", q.id)).await\n}";
    assert_eq!(classes("src/a.rs", named), vec!["sql_injection"]);

    let destructured = "async fn f(Query(Filter { id, .. }): Query<Filter>) -> String {\n    sqlx::query(&format!(\"{}\", id)).await\n}";
    assert_eq!(classes("src/a.rs", destructured), vec!["sql_injection"]);

    // A literal query with no input is not a finding.
    let literal = "async fn f() -> String {\n    sqlx::query(\"select 1\").await\n}";
    assert!(scan("src/a.rs", literal).is_empty());
}

#[test]
fn php_superglobals_reach_sinks() {
    let sql = "function show() {\n    $id = $_GET['id'];\n    mysqli_query($conn, \"SELECT * FROM t WHERE id = $id\");\n}";
    assert_eq!(classes("app/C.php", sql), vec!["sql_injection"]);

    // Prepared statements, escapeshellarg, basename and allowed_classes clear it.
    let prepared = "function show() {\n    $id = $_GET['id'];\n    $stmt = $conn->prepare(\"SELECT 1 WHERE id = ?\");\n    $stmt->bind_param(\"s\", $id);\n}";
    assert!(
        scan("app/C.php", prepared).is_empty(),
        "prepared statement must not fire"
    );

    let escaped = "function export() {\n    $dir = $_GET['dir'];\n    system(\"tar -czf out.tgz \" . escapeshellarg($dir));\n}";
    assert!(
        scan("app/C.php", escaped).is_empty(),
        "escapeshellarg must clear it"
    );

    let based = "function view() {\n    $page = $_GET['page'];\n    include(__DIR__ . \"/\" . basename($page));\n}";
    assert!(
        scan("app/C.php", based).is_empty(),
        "basename must clear it"
    );
}

#[test]
fn php_foreach_and_extract_bind_input() {
    let each = "function save() {\n    foreach ($_POST as $key => $value) {\n        mysqli_query($conn, \"SELECT \" . $value);\n    }\n}";
    let found = classes("app/C.php", each);
    assert!(found.contains(&"sql_injection"), "{found:?}");

    let extract = "function bulk() {\n    extract($_POST);\n    return $items;\n}";
    assert_eq!(classes("app/C.php", extract), vec!["mass_assignment"]);
}

#[test]
fn php_config_findings_need_no_flow() {
    let tls = "curl_setopt($ch, CURLOPT_SSL_VERIFYPEER, false);";
    assert_eq!(classes("app/C.php", tls), vec!["tls_no_verify"]);

    let unserialize = "function restore() {\n    return unserialize($_POST['blob']);\n}";
    assert_eq!(classes("app/C.php", unserialize), vec!["deserialization"]);

    let hash = "function h($password) {\n    return md5($password);\n}";
    assert_eq!(classes("app/C.php", hash), vec!["weak_crypto"]);
}

#[test]
fn php_is_no_longer_an_unmeasured_language() {
    assert!(!crate::cmd::exts::UNSUPPORTED_CODE_EXTS.contains(&"php"));
    assert!(crate::cmd::scan::rules::lang_for("app/Controller.php").is_some());
    assert!(crate::cmd::scan::rules::is_generated_path(
        "app/vendor/laravel/framework/src/Illuminate/Http/Request.php"
    ));
}

#[test]
fn rust_and_go_sinks() {
    // Rust input arrives as an extractor parameter, not an assignment.
    let rs = "async fn f(Query(q): Query<Filter>) -> String {\n    sqlx::query(&format!(\"select * from t where id = {}\", q.id)).await\n}\n";
    let found = crate::cmd::scan::run_file("src/db.rs", rs);
    assert!(
        found.iter().any(|f| f.rule.class == "sql_injection"),
        "{:?}",
        found
            .iter()
            .map(|f| (f.rule.class, f.line))
            .collect::<Vec<_>>()
    );

    let go = "id := r.URL.Query().Get(\"id\")\ndb.QueryRow(\"select * from t where id = \" + id)\n";
    let found = crate::cmd::scan::run_file("main.go", go);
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
            // Every class the scanner emits must be in the one attack table.
            assert!(
                crate::cmd::attack::lookup(rule.class).is_some(),
                "{} is not in the attack table",
                rule.class
            );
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
    let found = crate::cmd::scan::run_file("src/api.rs", src);
    assert!(
        found.iter().any(|f| f.rule.class == "sql_injection"),
        "findings={:?}",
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

#[test]
fn sql_injection_requires_reachable_input() {
    let tainted = "app.get('/r', (req, res) => {\n  const id = req.query.id;\n  db.query(`select * from records where id = ${id}`);\n});";
    assert_eq!(classes("src/r.js", tainted), vec!["sql_injection"]);

    // Parameterised: same sink, bound parameters, no finding.
    let safe = "app.get('/r', (req, res) => {\n  db.query('select * from records where id = ?', [req.query.id]);\n});";
    assert!(
        scan("src/r.js", safe).is_empty(),
        "parameterised query must not fire"
    );

    // Constant query: a sink with no user input is not a finding.
    let constant = "db.query('select 1');";
    assert!(scan("src/r.js", constant).is_empty());
}

#[test]
fn command_injection_and_ssrf_follow_the_flow() {
    let js = "const cmd = req.query.cmd;\nexec(cmd);\n";
    assert_eq!(classes("src/x.js", js), vec!["command_injection"]);

    let py = "target = request.args.get('url')\nreturn requests.get(target)\n";
    assert_eq!(classes("api/x.py", py), vec!["ssrf"]);
}

#[test]
fn python_f_string_sql_and_exec_are_caught() {
    let py = "uid = request.args['id']\ncursor.execute(f'select * from users where id = {uid}')\n";
    assert_eq!(classes("api/x.py", py), vec!["sql_injection"]);

    let param = "cursor.execute('select * from users where id = %s', (request.args['id'],))\n";
    assert!(
        scan("api/x.py", param).is_empty(),
        "DB-API placeholders must not fire"
    );
}

#[test]
fn unsafe_deserialisation_and_ssti() {
    let py = "import pickle\npickle.loads(request.data)\n";
    assert_eq!(classes("api/x.py", py), vec!["deserialization"]);

    let ssti = "t = request.args['t']\nreturn render_template_string(t)\n";
    assert_eq!(classes("api/x.py", ssti), vec!["ssti"]);
}

#[test]
fn disabled_verification_is_reported_without_a_flow() {
    let js = "const decoded = jwt.decode(token);\n";
    assert_eq!(classes("src/auth.js", js), vec!["jwt_no_verify"]);
    let py = "jwt.decode(token, options={'verify_signature': False})\n";
    assert_eq!(classes("api/auth.py", py), vec!["jwt_no_verify"]);
    let tls = "const agent = new https.Agent({ rejectUnauthorized: false });\n";
    assert_eq!(classes("src/http.js", tls), vec!["tls_no_verify"]);
}

#[test]
fn secrets_and_weak_crypto() {
    let js = "const key = 'AKIAIOSFODNN7EXAMPLE';\n";
    assert_eq!(classes("src/aws.js", js), vec!["hardcoded_secret"]);

    let placeholder = "const apiKey = process.env.API_KEY;\n";
    assert!(
        scan("src/aws.js", placeholder).is_empty(),
        "env lookup is not a secret"
    );

    let md5 = "const h = crypto.createHash('md5').update(pw).digest('hex');\n";
    assert_eq!(classes("src/hash.js", md5), vec!["weak_crypto"]);
}

#[test]
fn generated_and_vendored_code_is_not_scanned() {
    for path in [
        "node_modules/express/lib/router.js",
        "web/dist/app.js",
        "src/app.min.js",
        "vendor/github.com/x/y.go",
        "target/debug/build/x.rs",
    ] {
        assert!(crate::cmd::scan::rules::is_generated_path(path), "{path}");
    }
    assert!(!crate::cmd::scan::rules::is_generated_path("src/routes.js"));
}

#[test]
fn test_fixtures_are_not_scanned() {
    assert!(crate::cmd::scan::rules::is_test_path("crates/x/tests/a.rs"));
    assert!(crate::cmd::scan::rules::is_test_path("web/__tests__/a.ts"));
    assert!(crate::cmd::scan::rules::is_test_path(
        "internal/fixtures/a.go"
    ));
    assert!(!crate::cmd::scan::rules::is_test_path("src/routes.js"));
}

#[test]
fn sql_built_in_a_variable_reaches_the_query() {
    let go = "func q(c *gin.Context) {\n\tid := c.Query(\"id\")\n\tq := \"select * from t where id = \" + id\n\tdb.Query(q)\n}";
    assert_eq!(classes("main.go", go), vec!["sql_injection"]);
    // The input is a bound parameter; only the query argument is read.
    let go_bound = "func q(c *gin.Context) {\n\tid := c.Query(\"id\")\n\tq := \"select * from t where id = $1\"\n\tdb.Query(q, id)\n}";
    assert!(scan("main.go", go_bound).is_empty());

    let js = "app.get('/r', (req, res) => {\n  const id = req.query.id;\n  const sql = `select * from t where id = ${id}`;\n  db.query(sql);\n});";
    assert_eq!(classes("src/r.js", js), vec!["sql_injection"]);
    let js_bound = "app.get('/r', (req, res) => {\n  const sql = 'select * from t where id = ?';\n  db.query(sql, [req.query.id]);\n});";
    assert!(scan("src/r.js", js_bound).is_empty());
}

#[test]
fn request_input_rendered_as_html_is_xss() {
    let tsx = "export function V({ req }: P) {\n  const html = req.query.html;\n  return <div dangerouslySetInnerHTML={{ __html: html }} />;\n}";
    assert_eq!(classes("web/V.tsx", tsx), vec!["xss"]);
    // Only the rendered expression is read, not the rest of the statement.
    let other = "export function V({ req }: P) {\n  const html = marked(readme);\n  return <div dangerouslySetInnerHTML={{ __html: html }} title={req.query.t} />;\n}";
    assert!(scan("web/V.tsx", other).is_empty());
}
