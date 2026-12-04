//! The curl installer, run against stub agents, cargo and git: no real install changes.
use std::path::PathBuf;
use std::process::{Command, Output};

struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new(name: &str, build_status: u8) -> Self {
        let dir =
            std::env::temp_dir().join(format!("krafter-installer-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("stubs")).unwrap();
        std::fs::create_dir_all(dir.join("home")).unwrap();
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        // The two files the installer and launcher read from a plugin checkout.
        for file in ["bin/krafter", "crates/krafter/Cargo.toml"] {
            let target = dir.join("template").join(file);
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::copy(repo.join(file), target).unwrap();
        }
        std::fs::copy(repo.join("install.sh"), dir.join("install.sh")).unwrap();
        let fixture = Self { dir };
        fixture.stub("git", "exit 0");
        fixture.stub("cc", "exit 0");
        for agent in ["claude", "codex", "pi"] {
            fixture.stub(agent, &agent_stub(agent));
        }
        let version = env!("CARGO_PKG_VERSION");
        fixture.stub(
            "cargo",
            &format!(
                "echo build >> \"$HOME/builds\"\n[ {build_status} = 0 ] || exit {build_status}\n\
                 while [ \"$1\" != --root ]; do shift; done\nmkdir -p \"$2/bin\"\n\
                 printf '#!/bin/sh\\necho krafter {version}\\n' > \"$2/bin/krafter\"\n\
                 chmod +x \"$2/bin/krafter\""
            ),
        );
        fixture
    }

    fn stub(&self, name: &str, body: &str) {
        let path = self.dir.join("stubs").join(name);
        std::fs::write(&path, format!("#!/bin/sh\nset -eu\n{body}\n")).unwrap();
        assert!(
            Command::new("chmod")
                .arg("+x")
                .arg(path)
                .status()
                .unwrap()
                .success()
        );
    }

    fn run(&self, agents: &[&str]) -> Output {
        Command::new("sh")
            .arg(self.dir.join("install.sh"))
            .args(agents)
            .env_clear()
            .env("HOME", self.dir.join("home"))
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", self.dir.join("stubs").display()),
            )
            .env("CLAUDE_CONFIG_DIR", self.dir.join("custom claude"))
            .env("CODEX_HOME", self.dir.join("custom codex"))
            .env("PI_CODING_AGENT_DIR", self.dir.join("custom pi"))
            .output()
            .unwrap()
    }

    fn commands(&self) -> String {
        std::fs::read_to_string(self.dir.join("home/commands")).unwrap_or_default()
    }
}

/// An agent CLI that logs its arguments and copies the plugin checkout where the real one would.
fn agent_stub(agent: &str) -> String {
    let listed = match agent {
        "claude" => r#"echo '[{"id":"krafter@krafter","scope":"user"}]'"#,
        "codex" => r#"echo '{"installed":[{"pluginId":"krafter@krafter"}],"available":[]}'"#,
        _ => r"printf 'User packages:\n  git:github.com/iaserrat/krafter\n'",
    };
    let target = match agent {
        "claude" => "$CLAUDE_CONFIG_DIR/plugins/marketplaces/krafter",
        "codex" => "$CODEX_HOME/.tmp/marketplaces/krafter",
        _ => "$PI_CODING_AGENT_DIR/git/github.com/iaserrat/krafter",
    };
    format!(
        "echo '{agent}' \"$*\" >> \"$HOME/commands\"\nmarker=\"$HOME/{agent}.installed\"\n\
         case \"$*\" in\n\
         'plugin list '*|list) if [ -f \"$marker\" ]; then {listed}; else echo '[]'; fi; exit ;;\n\
         'plugin install '*|'plugin add '*|'install '*) touch \"$marker\" ;;\n\
         'plugin update '*|'update '*) [ -f \"$marker\" ] || exit 1; [ ! -f \"$HOME/fail-update\" ] || exit 1 ;;\n\
         esac\n\
         target=\"{target}\"\n\
         if [ ! -d \"$target\" ]; then mkdir -p \"$target\"; cp -R \"$HOME/../template/.\" \"$target\"; fi"
    )
}

#[test]
fn selected_agents_share_one_build_and_reruns_update_without_rebuilding() {
    let fixture = Fixture::new("all", 0);
    for run in 0..2 {
        let result = fixture.run(&["claude", "codex", "pi"]);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(String::from_utf8_lossy(&result.stdout).contains("Installation complete"));
        let commands = fixture.commands();
        for install in [
            "claude plugin install krafter@krafter --scope user",
            "codex plugin add krafter@krafter",
            "pi install git:github.com/iaserrat/krafter",
        ] {
            assert_eq!(
                commands.lines().filter(|l| *l == install).count(),
                1,
                "{install}"
            );
        }
        for update in [
            "claude plugin update krafter@krafter",
            "codex plugin marketplace upgrade krafter",
            "pi update git:github.com/iaserrat/krafter",
        ] {
            assert_eq!(
                commands.lines().filter(|l| *l == update).count(),
                run,
                "{update}"
            );
        }
    }
    // One version, one build, shared by every agent's copy.
    let builds = std::fs::read_to_string(fixture.dir.join("home/builds")).unwrap();
    assert_eq!(builds, "build\n");
}

#[test]
fn the_shim_runs_the_installed_plugin() {
    let fixture = Fixture::new("shim", 0);
    let result = fixture.run(&["codex"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    // Codex and pi do not put the plugin's bin/ on PATH; the installer says how to.
    assert!(String::from_utf8_lossy(&result.stdout).contains(".krafter/bin:$PATH"));
    let shim = fixture.dir.join("home/.krafter/bin/krafter");
    let out = Command::new(&shim)
        .arg("--version")
        .env("HOME", fixture.dir.join("home"))
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        format!("krafter {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn a_failed_build_registers_nothing_and_reports_no_success() {
    let fixture = Fixture::new("failed", 101);
    let result = fixture.run(&["codex"]);
    assert!(!result.status.success());
    assert!(!String::from_utf8_lossy(&result.stdout).contains("Installation complete"));
    assert!(String::from_utf8_lossy(&result.stderr).contains("Build failed"));
    assert!(!fixture.commands().contains("codex plugin add"));
}

#[test]
fn a_failed_update_is_not_retried_as_a_fresh_install() {
    let fixture = Fixture::new("update-failed", 0);
    assert!(fixture.run(&["pi"]).status.success());
    std::fs::write(fixture.dir.join("home/commands"), "").unwrap();
    std::fs::write(fixture.dir.join("home/fail-update"), "").unwrap();
    assert!(!fixture.run(&["pi"]).status.success());
    let commands = fixture.commands();
    assert!(commands.contains("pi update git:github.com/iaserrat/krafter"));
    assert!(!commands.contains("pi install"));
}

#[test]
fn invalid_selection_and_truncated_download_make_no_changes() {
    let fixture = Fixture::new("invalid", 0);
    assert!(!fixture.run(&["codex", "unknown"]).status.success());
    assert!(!fixture.dir.join("home/commands").exists());
    let script = std::fs::read_to_string(fixture.dir.join("install.sh")).unwrap();
    let truncated = script
        .strip_suffix("}\n")
        .expect("the script ends in its guard brace");
    std::fs::write(fixture.dir.join("install.sh"), truncated).unwrap();
    assert!(!fixture.run(&["codex"]).status.success());
    assert!(!fixture.dir.join("home/commands").exists());
}
