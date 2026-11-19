use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Args {
    /// URL or path containing `{FUZZ}` where the file name goes.
    #[arg(long)]
    pub url: String,
    #[arg(long)]
    pub payloads: Option<String>,
    #[arg(long)]
    pub wordlist: Option<PathBuf>,
    #[arg(long = "header", value_name = "K: V")]
    pub headers: Vec<String>,
    /// Substring that proves the file was read (default: the built-in marker set).
    #[arg(long)]
    pub match_substr: Option<String>,
}
