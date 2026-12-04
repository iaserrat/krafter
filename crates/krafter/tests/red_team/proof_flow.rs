mod common;

use std::process::Command;

const VALID_JWT: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxIn0.vQHMObu-fEQFGqp2gPMlOYIth7OV-7xhBaNacfhA74I";

// The ledger is the gate. These tests drive the real binary end to end: record a
// finding, run a probe at it, then check the exit code. A critical finding opens
// the gate (exit 2); only the class's own probe reaching a terminal verdict closes it.

struct Case {
    dir: std::path::PathBuf,
    cfg: String,
}

impl Case {
    fn new(name: &str, port: u16) -> Self {
        let dir = std::env::temp_dir().join(format!("krafter-proof-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cfg = dir.join("redteam.toml");
        std::fs::write(
            &cfg,
            format!(
                "[http]\nbase_url = \"http://127.0.0.1:{port}\"\n[http.headers]\nX-User = \"A\"\n"
            ),
        )
        .unwrap();
        Self {
            dir,
            cfg: cfg.to_string_lossy().into_owned(),
        }
    }

    fn run(&self, args: &[&str]) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_krafter"))
            .arg("red-team")
            .arg("--config")
            .arg(&self.cfg)
            .args(args)
            .current_dir(&self.dir)
            .output()
            .expect("run krafter red-team")
    }

    fn gate_blocks(&self) -> bool {
        // check exits 2 while any gating row is unproven.
        self.run(&["ledger", "check"]).status.code() == Some(2)
    }
}

#[test]
fn a_critical_finding_blocks_until_proven_by_its_probe() {
    let port = common::start_server();
    let c = Case::new("jwt-proven", port);
    c.run(&[
        "ledger",
        "add",
        "H1",
        "--class",
        "jwt_no_verify",
        "--severity",
        "critical",
    ]);
    assert!(c.gate_blocks(), "a NEEDS-DYNAMIC critical must block");

    // The weak endpoint accepts an alg:none forgery: PROVEN by jwt -> gate opens.
    let v: serde_json::Value = serde_json::from_slice(
        &c.run(&[
            "--finding",
            "H1",
            "jwt",
            "--token",
            VALID_JWT,
            "--verify-url",
            "/jwt-weak",
        ])
        .stdout,
    )
    .unwrap();
    assert_eq!(v["status"], "PROVEN", "{v}");
    assert!(!c.gate_blocks(), "a PROVEN critical must not block");
}

#[test]
fn the_class_probe_failing_to_reproduce_closes_the_row() {
    let port = common::start_server();
    let c = Case::new("jwt-safe", port);
    c.run(&[
        "ledger",
        "add",
        "H1",
        "--class",
        "jwt_no_verify",
        "--severity",
        "critical",
    ]);

    // The strict endpoint rejects every forgery: COULD-NOT-REPRODUCE by the class's own
    // probe is a terminal verdict the report prints, so the row closes.
    let v: serde_json::Value = serde_json::from_slice(
        &c.run(&[
            "--finding",
            "H1",
            "jwt",
            "--token",
            VALID_JWT,
            "--verify-url",
            "/jwt-strict",
        ])
        .stdout,
    )
    .unwrap();
    assert_eq!(v["status"], "COULD-NOT-REPRODUCE", "{v}");
    assert!(
        !c.gate_blocks(),
        "a reproduced-negative critical must close"
    );
}

#[test]
fn a_probe_other_than_the_class_probe_leaves_the_gate_closed() {
    let port = common::start_server();
    let c = Case::new("wrong-probe", port);
    c.run(&[
        "ledger",
        "add",
        "H1",
        "--class",
        "jwt_no_verify",
        "--severity",
        "critical",
    ]);
    // headers runs and records a status, but it is not jwt's proof.
    c.run(&["--finding", "H1", "headers", "--url", "/"]);
    let check = c.run(&["ledger", "check"]);
    assert_eq!(check.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&check.stdout).contains("must be proven with `jwt`"));
}

#[test]
fn a_manual_class_closes_only_by_an_explicit_block() {
    let port = common::start_server();
    let c = Case::new("manual", port);
    c.run(&[
        "ledger",
        "add",
        "H1",
        "--class",
        "hardcoded_secret",
        "--severity",
        "critical",
    ]);
    assert!(
        c.gate_blocks(),
        "a manual critical must block until handled"
    );
    c.run(&["ledger", "block", "H1", "--reason", "manual-only"]);
    assert!(!c.gate_blocks());
}

#[test]
fn a_probe_on_an_unreachable_target_leaves_the_gate_closed() {
    let dead = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let c = Case::new("jwt-dead", dead);
    c.run(&[
        "ledger",
        "add",
        "H1",
        "--class",
        "jwt_no_verify",
        "--severity",
        "critical",
    ]);
    let v: serde_json::Value = serde_json::from_slice(
        &c.run(&[
            "--finding",
            "H1",
            "jwt",
            "--token",
            VALID_JWT,
            "--verify-url",
            "/jwt-weak",
        ])
        .stdout,
    )
    .unwrap();
    assert_eq!(v["status"], "INCONCLUSIVE", "{v}");
    assert!(
        c.gate_blocks(),
        "an INCONCLUSIVE critical must stay blocked"
    );
}

#[test]
fn a_finding_cannot_be_self_declared_proven() {
    let port = common::start_server();
    let c = Case::new("self-proven", port);
    // add records the white-box phase; it may not assert a probe status.
    let out = c.run(&[
        "ledger",
        "add",
        "H1",
        "--class",
        "jwt_no_verify",
        "--severity",
        "critical",
        "--status",
        "PROVEN",
    ]);
    assert!(!out.status.success(), "add --status PROVEN must be refused");
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .to_lowercase()
            .contains("proven"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn an_explicit_block_opens_the_gate() {
    let port = common::start_server();
    let c = Case::new("blocked", port);
    c.run(&[
        "ledger",
        "add",
        "H1",
        "--class",
        "jwt_no_verify",
        "--severity",
        "critical",
    ]);
    c.run(&["ledger", "block", "H1", "--reason", "no-local-instance"]);
    assert!(
        !c.gate_blocks(),
        "an explicitly blocked finding must not gate"
    );
}
