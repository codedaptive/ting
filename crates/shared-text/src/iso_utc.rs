//! `iso_utc`: a time as JavaScript's `Date.prototype.toISOString` writes it. Shared because tools (the status text)
//! and sync (the builder log lines) both write times this way.

/// `YYYY-MM-DDTHH:MM:SS.mmmZ` for `ms` milliseconds since the epoch, UTC, by the civil-from-days count (proleptic
/// Gregorian). Before the epoch counts back, as JavaScript does; years past 9999 print with more digits, where
/// JavaScript would print a signed six-digit year (no index holds such a time).
pub fn iso_utc(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let millis = ms.rem_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{millis:03}Z",
        rem / 3_600,
        rem % 3_600 / 60,
        rem % 60,
    )
}
