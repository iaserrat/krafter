mod common;

#[test]
fn cors_probe_runs_and_returns_json() {
    let port = common::start_server();
    let cfg = common::write_config(port);
    let v = common::run_red_team(
        &cfg,
        &[
            "cors",
            "--url",
            "/records/1",
            "--origin",
            "https://evil.com",
        ],
    );
    assert_eq!(v["probe"], "cors");
    assert!(v["origins_probed"].as_u64().unwrap() > 0);
}

#[test]
fn cors_accepts_custom_origins() {
    let port = common::start_server();
    let cfg = common::write_config(port);
    let v = common::run_red_team(
        &cfg,
        &[
            "cors",
            "--url",
            "/records/1",
            "--origin",
            "https://evil.com",
            "--origin",
            "null",
        ],
    );
    assert_eq!(v["probe"], "cors");
    assert!(v["origins_probed"].as_u64().unwrap() >= 2);
}

#[test]
fn cors_detects_reflected_origin_with_credentials() {
    let port = common::start_server();
    let cfg = common::write_config(port);
    let v = common::run_red_team(
        &cfg,
        &["cors", "--url", "/cors", "--origin", "https://evil.com"],
    );
    assert_eq!(v["verdict"], "CORS MISCONFIGURATION");
    let issues: Vec<&str> = v["results"][0]["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i.as_str().unwrap())
        .collect();
    assert!(issues.contains(&"origin-reflected"), "issues: {issues:?}");
    assert!(
        issues.contains(&"credentials-allowed"),
        "issues: {issues:?}"
    );
}
