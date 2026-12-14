use builder_queue::JobKind;
use shared_text::iso_utc;

/// The kind's serde name (`cold-build`, `watch-sync`, ...), the fork's `JobKind` string.
pub fn kind_name(kind: JobKind) -> String {
    serde_json::to_value(kind).ok().and_then(|value| value.as_str().map(str::to_string)).unwrap_or_default()
}

/// The fork's `JobEvent`: a job started, or ended (`error`: why it failed, `None` when it succeeded).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobEvent {
    Start { kind: JobKind, root: String },
    End { kind: JobKind, root: String, error: Option<String> },
}

/// How many characters of a failure the line keeps, as the fork's `oneLine`.
const MAX_ERROR_CHARS: usize = 300;

/// `<ISO8601> job start <kind> <root>` or `<ISO8601> job end <kind> <root> ok|failed: <msg>`, stamped `now_ms`
/// (milliseconds since the epoch, UTC, with a four-digit minimum year). The message is one line: its
/// whitespace runs become single spaces, and past 300 characters it is cut and ends in `...`.
pub fn format_job_line(event: &JobEvent, now_ms: u64) -> String {
    let stamp = job_stamp(now_ms);
    match event {
        JobEvent::Start { kind, root } => format!("{stamp} job start {} {root}", kind_name(*kind)),
        JobEvent::End { kind, root, error } => {
            let end = match error {
                None => "ok".to_string(),
                Some(error) => format!("failed: {}", one_line(error)),
            };
            format!("{stamp} job end {} {root} {end}", kind_name(*kind))
        }
    }
}

/// The fork's `oneLine` (an empty message stays empty).
fn one_line(error: &str) -> String {
    let line = error.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() > MAX_ERROR_CHARS {
        return format!("{}...", line.chars().take(MAX_ERROR_CHARS).collect::<String>());
    }
    line
}

/// Keep the full unsigned clock even when the shared formatter's signed input cannot hold it.
fn job_stamp(ms: u64) -> String {
    if let Ok(ms) = i64::try_from(ms) {
        return iso_utc(ms);
    }

    // Gregorian dates repeat every 400 years (146_097 days), so whole cycles change only the year.
    // The remainder fits i64 and formats within 1970..=2369: four ASCII year digits and an unchanged suffix.
    const CYCLE_MS: u64 = 12_622_780_800_000;
    let mut stamp = iso_utc((ms % CYCLE_MS) as i64);
    stamp.replace_range(
        ..4,
        &(stamp[..4].bytes().fold(0_u64, |year, digit| year * 10 + u64::from(digit - b'0')) + 400 * (ms / CYCLE_MS))
            .to_string(),
    );
    stamp
}
