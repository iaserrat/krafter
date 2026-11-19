//! The one place krafter reads the clock: the date in a report's file name.

const SECS_PER_DAY: u64 = 86_400;

/// Local date, from the system clock: the only place krafter reads it, and it
/// never reaches a measurement.
pub(super) fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = secs / SECS_PER_DAY;
    let date = civil(days as i64);
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

/// Days since the epoch to a civil date (Howard Hinnant's algorithm).
fn civil(days: i64) -> Civil {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    Civil {
        year: if m <= 2 { y + 1 } else { y },
        month: m,
        day: d,
    }
}

/// A calendar date, as `today` prints it.
struct Civil {
    year: i64,
    month: u32,
    day: u32,
}
