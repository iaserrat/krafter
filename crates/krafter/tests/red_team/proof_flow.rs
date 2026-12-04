mod common;

use std::process::Command;

const VALID_JWT: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxIn0.vQHMObu-fEQFGqp2gPMlOYIth7OV-7xhBaNacfhA74I";

// The ledger is the gate. These tests drive the real binary end to end: record a
// finding, run a probe at it, then check the exit code. A critical finding opens
// the gate (exit 2) and only a PROVEN probe result by the right mechanism closes it.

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
fn a_probe_that_does_not_prove_leaves_the_gate_closed() {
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

    // The strict endpoint rejects every forgery: COULD-NOT-REPRODUCE. A crude
    // probe failing to reproduce a critical is not proof of safety; it must still block.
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
    assert!(c.gate_blocks(), "an unproven critical must stay blocked");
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
