//! The taint window per language: which declarations bind request input.

use super::{classes, scan};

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
