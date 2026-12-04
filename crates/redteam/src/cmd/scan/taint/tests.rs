use super::File;
use crate::cmd::scan::rules::lang_for;

/// The flow into the first occurrence of `sink` in `src`, as JS.
fn flow(src: &str, sink: &str) -> Option<super::Flow> {
    let file = File::parse("a.js", src, lang_for("a.js").expect("js"));
    file.flow(src.find(sink).expect("sink in source"), None, None)
}

#[test]
fn inline_source_is_direct() {
    let src = "db.query(`select * from t where id = ${req.query.id}`);";
    assert!(flow(src, "db.query").expect("tainted").direct);
}

#[test]
fn assignment_two_lines_up_is_followed() {
    let src = "const id = req.query.id;\nconst sql = `select * from records where id = ${id}`;\ndb.query(sql);";
    let flow = flow(src, "db.query").expect("tainted");
    assert!(!flow.direct);
    assert!(
        flow.via.iter().any(|v| v.contains("id = req.query.id")),
        "{:?}",
        flow.via
    );
}

#[test]
fn taint_alone_does_not_know_about_parameterisation() {
    // The source is present, so this IS a flow; the rule's safe pattern clears it.
    let src = "db.query('select * from t where id = ?', [req.query.id]);";
    assert!(flow(src, "db.query").is_some());
}

#[test]
fn an_unrelated_variable_does_not_taint() {
    let src = "const id = req.query.id;\nconst other = 'literal';\ndb.query(`select * from t where x = ${other}`);";
    assert!(flow(src, "db.query").is_none());
}

#[test]
fn a_guard_between_input_and_sink_ends_the_flow() {
    let src = "const target = req.body.url;\nif (new URL(target).host !== 'api.internal.example') return res.sendStatus(400);\nconst body = await fetch(target);";
    assert!(
        flow(src, "fetch(").is_none(),
        "host allowlist must clear the flow"
    );
}

#[test]
fn a_sanitizer_ends_the_flow_at_the_assignment_or_the_sink() {
    let at_assignment =
        "const name = path.basename(req.query.name);\nfs.readFile('/srv/' + name, cb);";
    assert!(flow(at_assignment, "fs.readFile").is_none());
    let at_sink = "fs.readFile(path.basename(req.query.name), cb);";
    assert!(flow(at_sink, "fs.readFile").is_none());
}

#[test]
fn a_sanitized_copy_of_a_tainted_name_is_clean() {
    let src = "const raw = req.query.name;\nconst name = path.basename(raw);\nfs.readFile('/srv/' + name, cb);";
    assert!(flow(src, "fs.readFile").is_none());
}

#[test]
fn a_short_name_does_not_match_inside_a_longer_one() {
    let src = "const id = req.query.id;\ndb.query(`select * from t where user_id = ${userId}`);";
    assert!(flow(src, "db.query").is_none());
}

#[test]
fn a_variable_in_a_sibling_handler_does_not_taint() {
    let src = "app.get('/a', (req, res) => {\n  const id = req.query.id;\n});\napp.get('/b', (req, res) => {\n  db.query(`select ${id}`);\n});";
    assert!(flow(src, "db.query").is_none());
}

#[test]
fn an_enclosing_handler_variable_reaches_a_nested_callback() {
    let src = "app.get('/a', (req, res) => {\n  const id = req.query.id;\n  rows.forEach((r) => {\n    db.query(`select ${id}`);\n  });\n});";
    assert!(flow(src, "db.query").is_some());
}

#[test]
fn a_multi_line_sink_call_is_one_statement() {
    let src = "const id = req.query.id;\ndb.query(\n  `select * from t where id = ${id}`\n);";
    assert!(flow(src, "db.query").is_some());
}

#[test]
fn a_guard_in_the_handler_clears_a_sink_in_a_nested_callback() {
    let src = "app.post('/a', (req, res) => {\n  const target = req.body.url;\n  if (new URL(target).host !== 'api.internal') return res.sendStatus(400);\n  urls.forEach((u) => {\n    fetch(target);\n  });\n});";
    assert!(
        flow(src, "fetch(").is_none(),
        "the handler's host check must clear it"
    );
}

#[test]
fn a_guard_in_a_sibling_handler_does_not_clear() {
    let src = "function setup(app) {\n  app.post('/a', (req, res) => {\n    if (new URL(target).host !== 'x') return;\n  });\n  app.post('/b', (req, res) => {\n    const target = req.body.url;\n    fetch(target);\n  });\n}";
    assert!(
        flow(src, "fetch(").is_some(),
        "a check in another handler guards nothing here"
    );
}

#[test]
fn php_between_html_follows_the_assignment() {
    let src = "<html>\n<?php\n$id = $_GET['id'];\nmysqli_query($conn, \"SELECT * FROM t WHERE id = $id\");\n?>\n<p>x</p>";
    let file = File::parse("a.php", src, lang_for("a.php").expect("php"));
    let flow = file
        .flow(src.find("mysqli_query").expect("sink"), None, None)
        .expect("tainted");
    assert!(!flow.direct, "{:?}", flow.via);
    assert!(
        flow.via.iter().any(|v| v.starts_with("id = $_GET")),
        "{:?}",
        flow.via
    );
}
