//! The command line: global target flags, one subcommand per probe, and the
//! dispatch that resolves config and scope before running it.

mod commands;
mod flags;
mod run;

pub use flags::Cli;
pub use run::run;
