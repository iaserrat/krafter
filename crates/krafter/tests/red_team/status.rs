mod common;

// The ledger reads `status`, never the verdict prose. Unreachable is not "safe":
// a probe that got no response must report INCONCLUSIVE, never COULD-NOT-REPRODUCE.

const STATUSES: [&str; 4] = ["PROVEN", "LIKELY", "COULD-NOT-REPRODUCE", "INCONCLUSIVE"];
const JWT: &str = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.c2ln";

fn closed_port() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

fn probes(port: u16) -> Vec<(bool, Vec<String>)> {
    let base = format!("http://127.0.0.1:{port}");
    let read_only: Vec<Vec<&str>> = vec![
        vec![
            "sweep",
            "--url",
            "/records/{id}",
            "--range",
            "1-3",
            "--compare",
            "b",
        ],
        vec![
            "matrix",
            "--url",
            "/records/1",
            "--methods",
            "GET,HEAD",
            "--profiles",
            "b",
        ],
        vec!["cors", "--url", "/"],
        vec!["headers", "--url", "/"],
        vec!["discover"],
        vec!["params", "--url", "/search"],
        vec!["redirect", "--url", "/go?next={FUZZ}"],
        vec!["jwt", "--token", JWT, "--verify-url", "/me"],
        vec!["fuzz", "--url", "/q?x={FUZZ}", "--payloads", "sqli"],
        vec![
            "timing",
            "--url",
            "/login?u={VAR}",
            "--a-value",
            "a",
            "--b-value",
            "b",
            "--samples",
            "3",
        ],
    ];
    let mutating: Vec<Vec<String>> = vec![
        [
            "bopla",
            "--url",
            "/me",
            "--read-url",
            "/me",
            "--field",
            "role=admin",
        ]
        .map(String::from)
        .to_vec(),
        vec![
            "race".into(),
            "--url".into(),
            "/redeem".into(),
            "--count".into(),
            "2".into(),
        ],
        vec!["smuggle".into(), "--url".into(), base.clone()],
    ];
    let mut out: Vec<(bool, Vec<String>)> = read_only
        .into_iter()
        .map(|a| (false, a.into_iter().map(String::from).collect()))
        .collect();
    out.extend(mutating.into_iter().map(|a| (true, a)));
    out.push((
        false,
        ["gql", "--url", base.as_str(), "--introspection"]
            .map(String::from)
            .to_vec(),
    ));
    out
}

#[test]
fn unreachable_target_is_inconclusive_for_every_probe() {
    let port = closed_port();
    let cfg = common::write_config(port);
    for (mutating, args) in probes(port) {
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_krafter"));
        cmd.args(["red-team", "--config", &cfg]);
        if mutating {
            cmd.arg("--mutating");
        }
        let out = cmd.args(&args).output().expect("run krafter red-team");
        // timing refuses loudly with no clean samples (no document, non-zero exit):
        // fail-closed too. Any other refusal hides the probe from this check.
        if args[0] == "timing" && !out.status.success() && out.stdout.is_empty() {
            continue;
        }
        let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "{}: non-JSON ({e}): {}",
                args[0],
                String::from_utf8_lossy(&out.stdout)
            )
        });
        let status = v["status"].as_str().unwrap_or_default();
        assert!(STATUSES.contains(&status), "{}: no status in {v}", args[0]);
        assert_eq!(status, "INCONCLUSIVE", "{}: {v}", args[0]);
    }
}
