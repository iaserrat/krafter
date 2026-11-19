use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Args {
    /// URL or path containing `{FUZZ}` where the redirect target goes.
    #[arg(long)]
    pub url: String,
    /// Comma-separated payload override (default: a built-in set).
    #[arg(long)]
    pub payloads: Option<String>,
    /// Read payloads from a file, one per line.
    #[arg(long)]
    pub wordlist: Option<PathBuf>,
    #[arg(long = "header", value_name = "K: V")]
    pub headers: Vec<String>,
}
