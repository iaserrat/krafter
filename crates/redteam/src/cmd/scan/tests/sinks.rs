use super::{classes, scan};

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
