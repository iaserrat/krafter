mod common;
mod redirect_fixtures;

use redirect_fixtures::start_redirect_fixture;

#[test]
fn flags_an_open_redirect() {
    let port = start_redirect_fixture();
    let cfg = common::write_config(port);
    let v = common::run_red_team(&cfg, &["redirect", "--url", "/vuln?next={FUZZ}"]);
    assert_eq!(v["verdict"], "OPEN REDIRECT", "{v:#}");
    let findings = v["findings"].as_array().unwrap();
    assert!(
        findings
            .iter()
            .any(|f| f["location"].as_str().unwrap().contains("evil.example")),
        "{v:#}"
    );
}
