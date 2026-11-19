/// `krafter contract callers --symbol <name>` — every call site in the repository, with the
/// import resolution the honest answer needs.
#[derive(clap::Args)]
pub struct Args {
    /// Symbol name to find (unqualified, as callers spell it).
    #[arg(long)]
    pub symbol: String,
}
