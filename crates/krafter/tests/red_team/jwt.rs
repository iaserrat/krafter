mod common;

const VALID: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxIn0.vQHMObu-fEQFGqp2gPMlOYIth7OV-7xhBaNacfhA74I";

fn probe_jwt(verify_url: &str) -> serde_json::Value {
    let port = common::start_server();
    let cfg = common::write_config(port);
    common::run_red_team(&cfg, &["jwt", "--token", VALID, "--verify-url", verify_url])
}

// The endpoint verifies the signature and rejects every forgery: SAFE, and since
// the invalid-signature control is rejected, the result is conclusive.
#[test]
fn jwt_clears_an_endpoint_that_verifies_signatures() {
    let v = probe_jwt("/jwt-strict");
    assert_eq!(v["probe"], "jwt");
    assert!(v["attacks_probed"].as_u64().unwrap() > 0);
    assert_eq!(v["status"], "COULD-NOT-REPRODUCE", "{v}");
    assert_eq!(v["vulnerable_count"], 0, "{v}");
}

// The endpoint accepts an `alg: none` forgery while rejecting the bad-signature
// control: a real bypass, PROVEN.
#[test]
fn jwt_proves_an_alg_none_bypass() {
    let v = probe_jwt("/jwt-weak");
    assert_eq!(v["status"], "PROVEN", "{v}");
    assert!(v["vulnerable_count"].as_u64().unwrap() > 0, "{v}");
}
