use super::Ctx;

fn ctx(mutating: bool, dry_run: bool) -> Ctx {
    Ctx {
        base_url: None,
        http: super::HttpOpts {
            timeout: std::time::Duration::from_millis(1000),
            insecure_tls: false,
            proxy: None,
            user_agent: "rtk-test".into(),
            headers: Default::default(),
        },
        concurrency: 1,
        allow_remote: false,
        allow_hosts: Vec::new(),
        profiles: Default::default(),
        mutating,
        dry_run,
        finding: None,
    }
}

#[test]
fn mutation_needs_the_flag() {
    let err = ctx(false, false)
        .authorize_mutation("bopla", &["PATCH /account".into()])
        .unwrap_err()
        .to_string();
    assert!(err.contains("--mutating"), "{err}");
    assert!(err.contains("PATCH /account"), "{err}");
}

#[test]
fn dry_run_is_authorized_but_tells_the_caller_to_stop() {
    let stop = ctx(true, true)
        .authorize_mutation("race", &["POST /redeem x20".into()])
        .unwrap();
    assert!(stop);
    let send = ctx(true, false)
        .authorize_mutation("race", &["POST /redeem x20".into()])
        .unwrap();
    assert!(!send);
}
