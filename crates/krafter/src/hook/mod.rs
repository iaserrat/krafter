//! `krafter hook` — the six entry points `hooks/hooks.json` calls. The host
//! passes its event JSON on stdin; this prints the response JSON on stdout.
//! Exit 0 in every case except `post-commit`, which exits 2 to wake Claude.
//! A crash, timeout or unparseable input ends in "nothing to say", never in a
//! broken session.

mod args;
mod edit;
mod gate;
mod io;
mod router;
mod session;

use args::Event;
use io::read_input;

pub use args::Args;
use edit::post_edit;
use gate::{post_commit, pre_push, stop};
use session::{session_start, user_prompt};

use crate::json;
use anyhow::Result;

/// The host caps context fields at 10,000 characters; staying well under keeps
/// the payload readable and cheap.
const MAX_CONTEXT: usize = 2_000;
const MAX_SESSION_CONTEXT: usize = 600;
const MAX_FINDINGS: usize = 5;
pub(super) const MODE_ENV: &str = "CLAUDE_PLUGIN_OPTION_HOOK_MODE";

pub fn run(args: Args) -> Result<()> {
    let input = read_input();
    let result = match args.event {
        Event::SessionStart => session_start(),
        Event::UserPrompt => user_prompt(&input),
        Event::PostEdit => post_edit(&input),
        Event::PostCommit => post_commit(&input),
        Event::PrePush => pre_push(&input),
        Event::Stop => stop(&input),
    };
    match result {
        Ok(Some(doc)) => {
            json::emit(&doc);
            Ok(())
        }
        Ok(None) => Ok(()),
        // A hook must never break the session: report and stay quiet.
        Err(e) => {
            eprintln!("[krafter] hook: {e}");
            Ok(())
        }
    }
}
