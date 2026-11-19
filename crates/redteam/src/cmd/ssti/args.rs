use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Args {
    /// URL or path containing `{FUZZ}` where the template goes.
    #[arg(long)]
    pub url: String,
    #[arg(long)]
    pub payloads: Option<String>,
    #[arg(long)]
    pub wordlist: Option<PathBuf>,
    #[arg(long = "header", value_name = "K: V")]
    pub headers: Vec<String>,
}
