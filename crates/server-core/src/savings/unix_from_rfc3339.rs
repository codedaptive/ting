use super::utc_rfc3339;

pub fn unix_from_rfc3339(text: &str) -> Option<u64> {
    let field = |at: usize, len: usize| -> Option<i64> {
        let digits = text.get(at..at + len)?;
        digits.bytes().all(|b| b.is_ascii_digit()).then(|| digits.parse().ok())?
    };
    let days = days_from_civil(field(0, 4)?, field(5, 2)?, field(8, 2)?);
    let seconds = days * 86_400 + field(11, 2)? * 3_600 + field(14, 2)? * 60 + field(17, 2)?;
    let unix = u64::try_from(seconds).ok()?;
    (utc_rfc3339(unix) == text).then_some(unix)
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
