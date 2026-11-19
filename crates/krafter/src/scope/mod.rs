//! `krafter scope` — the one-line-per-fact preamble a skill reads before it
//! loads: what the change is, what each group can measure in it, and what the
//! gates already know. Never fails: outside a repository it says so and exits 0.

mod args;
mod lines;
mod measure;
mod report;
mod tools;

use anyhow::Result;

pub use args::Args;

pub fn run(a: Args) -> Result<()> {
    match report::scope_markdown(&a) {
        Ok(text) => println!("{text}"),
        Err(e) => println!("krafter: {e}"),
    }
    Ok(())
}
