mod bopla_fixtures;
mod common;

use bopla_fixtures::start_resource_server;

const ADMIN_FIELD: &str = "is_admin=true";
fn args(read: bool) -> Vec<&'static str> {
    let mut a = vec!["bopla", "--url", "/records/1"];
    if read {
        a.extend(["--read-url", "/records/1"]);
    }
    a.extend(["--field", ADMIN_FIELD]);
    a
}

// Negative control: value pre-exists (admin default), so before==after. MUST clear.
#[test]
fn bopla_clears_preexisting_value() {
    let cfg = common::write_config(start_resource_server(true, true));
    let v = common::run_red_team_mutating(&cfg, &args(true));
    assert_eq!(v["accepted_fields"].as_array().unwrap().len(), 0, "{v:#}");
}

// False-positive oracle: write echoes the body but independent read stays default. MUST clear.
#[test]
fn bopla_clears_echo_only_server() {
    let cfg = common::write_config(start_resource_server(false, false));
    let v = common::run_red_team_mutating(&cfg, &args(true));
    assert_eq!(v["accepted_fields"].as_array().unwrap().len(), 0, "{v:#}");
    assert!(
        v["verdict"]
            .as_str()
            .unwrap()
            .to_lowercase()
            .contains("not"),
        "echo-only must not be flagged: {v:#}"
    );
}

// Detection: server truly persists the field; independent read confirms. MUST flag.
#[test]
fn bopla_flags_persisting_server() {
    let cfg = common::write_config(start_resource_server(true, false));
    let v = common::run_red_team_mutating(&cfg, &args(true));
    let accepted: Vec<&str> = v["accepted_fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f.as_str().unwrap())
        .collect();
    assert!(
        accepted.contains(&"is_admin"),
        "must flag persistence: {v:#}"
    );
    assert!(
        v["verdict"].as_str().unwrap().contains("MASS ASSIGNMENT"),
        "{v:#}"
    );
}

// No --read-url: echo is indistinguishable from persistence. MUST be inconclusive.
#[test]
fn bopla_inconclusive_without_read_url() {
    let cfg = common::write_config(start_resource_server(true, false));
    let v = common::run_red_team_mutating(&cfg, &args(false));
    assert_eq!(v["accepted_fields"].as_array().unwrap().len(), 0, "{v:#}");
    assert_eq!(v["results"][0]["status"], "inconclusive", "{v:#}");
}
