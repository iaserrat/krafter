#[derive(clap::Args)]
pub struct Args {
    /// Drop findings below this severity (critical|high|medium|low).
    #[arg(long)]
    pub min_severity: Option<String>,

    /// Scan only these classes (comma separated), e.g. sql_injection,ssrf.
    #[arg(long)]
    pub class: Option<String>,
}
