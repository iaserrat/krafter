//! Version strings to semver bump words, and the rank a gate compares.

/// Major, minor, patch of a version string, non-numeric parts ignored.
pub(super) struct Version {
    major: u64,
    minor: u64,
    patch: u64,
}

/// `major`, `minor`, `patch`, or `none` from two version strings.
pub fn bump(base: Option<&str>, head: Option<&str>) -> &'static str {
    match (base, head) {
        (Some(b), Some(h)) => {
            let (b, h) = (parts(b), parts(h));
            if b.major != h.major {
                "major"
            } else if b.minor != h.minor {
                "minor"
            } else if b.patch != h.patch {
                "patch"
            } else {
                "none"
            }
        }
        _ => "none",
    }
}

/// The rank a gate compares a declared bump against.
pub(super) fn declared_rank(base: &str, head: &str) -> u8 {
    match bump(Some(base), Some(head)) {
        "major" => 2,
        "minor" => 1,
        _ => 0,
    }
}

fn parts(v: &str) -> Version {
    let mut it = v.trim().split('.').map(|p| {
        p.chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<u64>()
            .unwrap_or(0)
    });
    Version {
        major: it.next().unwrap_or(0),
        minor: it.next().unwrap_or(0),
        patch: it.next().unwrap_or(0),
    }
}
