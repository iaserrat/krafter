use clap::Args as ClapArgs;

/// `krafter contract surface --paths a.rs b.ts` — the public contract surface of given files.
/// Working-tree contents by default; `--rev` reads them at a git ref instead, so
/// a base-side surface needs no temporary copy.
#[derive(ClapArgs)]
pub struct Args {
    /// Files to read the contract from.
    #[arg(long, required = true, num_args = 1..)]
    pub paths: Vec<String>,

    /// Read the files at this git ref instead of the working tree.
    #[arg(long)]
    pub rev: Option<String>,
}
