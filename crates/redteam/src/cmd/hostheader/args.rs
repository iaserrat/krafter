#[derive(clap::Args)]
pub struct Args {
    /// URL or path to request.
    #[arg(long)]
    pub url: String,
    #[arg(long = "header", value_name = "K: V")]
    pub headers: Vec<String>,
}
