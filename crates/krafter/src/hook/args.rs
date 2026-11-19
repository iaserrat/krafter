//! The six hook entry points, as the subcommands `hooks/hooks.json` calls.

use clap::Subcommand;

#[derive(clap::Args)]
pub struct Args {
    #[command(subcommand)]
    pub(super) event: Event,
}

#[derive(Subcommand)]
pub enum Event {
    /// Record the session's base commit and say what krafter is for.
    SessionStart,
    /// Route the prompt to the skill that serves it.
    UserPrompt,
    /// Report what one edited file newly broke.
    PostEdit,
    /// Check the commit that just landed; exit 2 to wake Claude on problems.
    PostCommit,
    /// Summarize the change before `git push` or `gh pr create`.
    PrePush,
    /// Block the stop while unaccepted fail-level findings remain.
    Stop,
}
