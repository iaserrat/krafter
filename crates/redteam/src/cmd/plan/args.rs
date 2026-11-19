#[derive(clap::Args)]
pub struct Args {
    /// Live target. Without it every step is marked as missing a base URL.
    #[arg(long)]
    pub base_url: Option<String>,

    /// Keep at most N steps.
    #[arg(long)]
    pub max: Option<usize>,

    /// At most ten lines, one per step.
    #[arg(long)]
    pub brief: bool,
}
