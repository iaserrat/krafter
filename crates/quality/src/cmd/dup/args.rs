use clap::Args as ClapArgs;

/// MOSS noise threshold: the k-gram length. Below it, matches are coincidental.
const DUP_K: usize = 12;
/// Shortest reported clone, in normalized tokens.
const DUP_MIN_TOKENS: usize = 50;
/// Secondary floor: kills one-line accidental matches.
const DUP_MIN_LINES: usize = 5;

/// `krafter quality dup` — deterministic clone detection. Reports only clones the change
/// introduces (including copies of pre-existing repo code); `--all` is a
/// whole-repo census.
#[derive(ClapArgs)]
pub struct Args {
    /// Every clone in the repository, not only the ones this change introduces.
    #[arg(long)]
    pub all: bool,
    /// Exact clones only (no identifier/literal normalization).
    #[arg(long)]
    pub type1: bool,
    #[arg(long, default_value_t = DUP_MIN_TOKENS)]
    pub min_tokens: usize,
    #[arg(long, default_value_t = DUP_K)]
    pub k: usize,
    #[arg(long, default_value_t = DUP_MIN_LINES)]
    pub min_lines: usize,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            all: false,
            type1: false,
            min_tokens: DUP_MIN_TOKENS,
            k: DUP_K,
            min_lines: DUP_MIN_LINES,
        }
    }
}
