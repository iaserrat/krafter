//! The group's global flags: target, scope, safety switches, identity.
use super::commands::Cmd;
use std::path::PathBuf;

/// The `krafter red-team` group: target flags plus one command.
#[derive(clap::Args)]
pub struct Cli {
    /// Config file (default: ./redteam.toml, then $KRAFTER_HOME/redteam.toml).
    #[arg(long, global = true)]
    pub(crate) config: Option<PathBuf>,

    /// Repo root (default: git toplevel of the current directory).
    #[arg(long, global = true)]
    pub(crate) repo: Option<PathBuf>,

    /// Base ref the change is measured against (default: origin/HEAD or main).
    #[arg(long, global = true)]
    pub(crate) base: Option<String>,

    /// What to measure: worktree (default), staged, branch, session,
    /// commit:<rev>, range:<a>..<b>, paths:<glob>, pr:<n>.
    #[arg(long, global = true)]
    pub(crate) scope: Option<String>,

    /// Probe a host that is not loopback. Off by default: every probe refuses
    /// a non-local target unless this is passed and the user agreed.
    #[arg(long, global = true)]
    pub(crate) allow_remote: bool,

    /// Permit probes that change target state (bopla, race, fuzz --mutate,
    /// smuggle, matrix with a state-changing verb). Needs the user's agreement.
    #[arg(long, global = true)]
    pub(crate) mutating: bool,

    /// Print the requests a probe would send, without sending them.
    #[arg(long, global = true)]
    pub(crate) dry_run: bool,

    /// Ledger finding id this probe's result belongs to.
    #[arg(long, global = true, value_name = "ID")]
    pub(crate) finding: Option<String>,

    /// Target origin every probe's `--url` resolves against, e.g.
    /// http://localhost:3000.
    #[arg(long, global = true)]
    pub(crate) base_url: Option<String>,

    /// Header sent with every request, e.g. `--auth 'Authorization: Bearer …'`.
    /// Repeat for several headers.
    #[arg(long, global = true, value_name = "Header: value")]
    pub(crate) auth: Vec<String>,

    /// Named identity, used by cross-user probes (`--profile b`). From
    /// redteam.toml or `identities --login`; `anon` sends no headers.
    #[arg(long, global = true, value_name = "name: Header: value")]
    pub(crate) profile: Vec<String>,

    #[command(subcommand)]
    pub(crate) cmd: Cmd,
}
