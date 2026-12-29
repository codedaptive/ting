use super::kind_name::kind_name;
use super::JobEvent;
use ::shared::iso_utc;

const MAX_ERROR_CHARS: usize = 300;

pub fn format_job_line(event: &JobEvent, now_ms: u64) -> String {
    let stamp = job_stamp(now_ms);
    match event {
        JobEvent::Fault { kind, root, message } => {
            format!("{stamp} tool fault {} {root}: {}", kind_name(*kind), one_line(message))
        }
        JobEvent::Start { kind, root } => format!("{stamp} job start {} {root}", kind_name(*kind)),
        JobEvent::End { kind, root, error } => {
            let end = match error {
                None => "ok".to_string(),
                Some(error) => format!("failed: {}", one_line(error)),
            };
            format!("{stamp} job end {} {root} {end}", kind_name(*kind))
        }
        JobEvent::CallWait { root, queued, job, waited_ms } => format!(
            "call-wait call=- folder={root} cause={} job={} waited_ms={waited_ms}",
            if *queued { "graph-queued" } else { "graph-blocked" },
            job.as_deref().unwrap_or("-")
        ),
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
        &(stamp[..4].bytes().fold(0_u64, |year, digit| year * 10 + u64::from(digit - b'0'))
            + 400 * (ms / CYCLE_MS))
            .to_string(),
    );
    stamp
}
