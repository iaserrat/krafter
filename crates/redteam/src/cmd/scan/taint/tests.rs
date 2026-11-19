use super::super::rules::Family;
use super::{flow, sources};
use regex::Regex;

fn src(patterns: &[&'static str]) -> &'static [Regex] {
    sources(patterns)
}

const JS: &[&str] = &[r"req\.(?:query|body)"];
const JS_BOUNDARY: &str = r"^\s*(?:app|router)\.(?:get|post|put|patch|delete|all|use)\(";

#[test]
fn inline_source_is_direct() {
    let lines = vec!["db.query(`select * from t where id = ${req.query.id}`);"];
    let flow = flow(&lines, 0, src(JS), JS_BOUNDARY, None, Family::Js).expect("tainted");
    assert!(flow.direct);
}

#[test]
fn assignment_two_lines_up_is_followed() {
    let lines = vec![
        "const id = req.query.id;",
        "const sql = `select * from records where id = ${id}`;",
        "db.query(sql);",
    ];
    let flow = flow(&lines, 2, src(JS), JS_BOUNDARY, None, Family::Js).expect("tainted");
    assert!(!flow.direct);
    assert!(
        flow.via.iter().any(|v| v.contains("id = req.query.id")),
        "{:?}",
        flow.via
    );
}

#[test]
fn taint_alone_does_not_know_about_parameterisation() {
    let lines = vec!["db.query('select * from t where id = ?', [req.query.id]);"];
    // The source is present, so this IS a flow; the parameterised safe
    // pattern is what clears it in the scanner. Taint alone cannot.
    assert!(flow(&lines, 0, src(JS), JS_BOUNDARY, None, Family::Js).is_some());
}

#[test]
fn an_unrelated_variable_does_not_taint() {
    let lines = vec![
        "const id = req.query.id;",
        "const other = 'literal';",
        "db.query(`select * from t where x = ${other}`);",
    ];
    assert!(flow(&lines, 2, src(JS), JS_BOUNDARY, None, Family::Js).is_none());
}

#[test]
fn a_guard_between_input_and_sink_ends_the_flow() {
    let lines = vec![
        "const target = req.body.url;",
        "if (new URL(target).host !== 'api.internal.example') return res.sendStatus(400);",
        "const body = await fetch(target);",
    ];
    assert!(
        flow(&lines, 2, src(JS), JS_BOUNDARY, None, Family::Js).is_none(),
        "host allowlist must clear the flow"
    );
}

#[test]
fn a_sanitizer_at_the_assignment_ends_the_flow() {
    let lines = vec![
        "const name = path.basename(req.query.name);",
        "fs.readFile('/srv/' + name, cb);",
    ];
    assert!(
        flow(&lines, 1, src(JS), JS_BOUNDARY, None, Family::Js).is_none(),
        "basename must clear the flow"
    );
}

#[test]
fn a_sanitizer_ends_the_flow() {
    let lines = vec!["fs.readFile(path.basename(req.query.name), cb);"];
    assert!(flow(&lines, 0, src(JS), JS_BOUNDARY, None, Family::Js).is_none());
}

#[test]
fn a_short_name_does_not_match_inside_a_longer_one() {
    let lines = vec![
        "const id = req.query.id;",
        "db.query(`select * from t where user_id = ${userId}`);",
    ];
    assert!(flow(&lines, 1, src(JS), JS_BOUNDARY, None, Family::Js).is_none());
}
