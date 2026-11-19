use super::{commands, finding, no_routes, rule};
use crate::cmd::plan::build;
use std::collections::BTreeMap;

#[test]
fn a_route_from_triage_fills_the_route_but_not_the_parameter() {
    let r = rule("sql_injection", "critical", "fuzz");
    let mut routes = crate::cmd::plan::routes::Routes::new();
    routes.insert(
        "src/routes.js".to_string(),
        vec![crate::cmd::plan::routes::Route {
            line: 5,
            path: "/records".to_string(),
        }],
    );
    let steps = build(
        &[finding("r-1", r, "src/routes.js", 7)],
        &routes,
        &BTreeMap::new(),
        Some("http://x"),
        true,
    );
    assert!(
        steps[0].command.contains("/records"),
        "{:?}",
        commands(&steps)
    );
    assert!(!steps[0].missing.contains(&"route"));
    assert!(steps[0].missing.contains(&"route_param"));
}

#[test]
fn without_a_target_every_step_says_what_it_is_missing() {
    let r = rule("sql_injection", "critical", "fuzz");
    let steps = build(
        &[finding("r-1", r, "src/a.js", 1)],
        &no_routes(),
        &BTreeMap::new(),
        None,
        false,
    );
    assert!(steps[0].missing.contains(&"base_url"));
    assert!(steps[0].command.contains("$BASE_URL"));

    // A cross-user probe cannot run without a second identity.
    let idor = rule("idor", "critical", "sweep");
    let steps = build(
        &[finding("r-2", idor, "src/a.js", 1)],
        &no_routes(),
        &BTreeMap::new(),
        Some("http://x"),
        false,
    );
    assert!(
        steps[0].missing.contains(&"identity_b"),
        "{:?}",
        steps[0].missing
    );
}

#[test]
fn every_scanner_class_has_a_template_or_is_unknown() {
    let known = [
        "sql_injection",
        "command_injection",
        "code_injection",
        "deserialization",
        "ssti",
        "path_traversal",
        "ssrf",
        "open_redirect",
        "nosql_injection",
        "mass_assignment",
        "prototype_pollution",
        "jwt_no_verify",
        "tls_no_verify",
        "weak_crypto",
        "insecure_random",
        "cors_misconfig",
        "debug_enabled",
        "hardcoded_secret",
        "ldap_injection",
        "xpath_injection",
        "redos",
        "insecure_cookie",
        "header_injection",
        "weak_tls",
        "xxe",
        "host_header",
    ];
    for class in known {
        assert!(
            crate::cmd::plan::steps::template(class).is_some(),
            "{class} has no plan template"
        );
    }
}
