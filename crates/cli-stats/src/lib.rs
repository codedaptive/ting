//! Report recorded estimates by repository, independently of the per-answer display switch.

use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::time::Duration;

const HELP: &str = "Usage: ccting stats [--since <duration>] [--json]
Report estimated tokens saved by repository and in total.
  --since <duration>   Whole days or hours (default 7d, for example 24h)
  --json               Print the report as JSON";

#[derive(Default, Serialize)]
struct Counts {
    answers: u64,
    tokens_saved: u128,
}

#[derive(Serialize)]
struct Repository {
    folder: String,
    #[serde(flatten)]
    counts: Counts,
}

#[derive(Serialize)]
struct Report<'a> {
    since: &'a str,
    repositories: Vec<Repository>,
    total: Counts,
}

/// Request only the chosen period. The reader supplies one folder and estimate per answer.
/// Help and bad arguments never access the log. A read failure discards the partial report.
pub fn stats(
    args: &[String],
    read: impl FnOnce(Duration, &mut dyn FnMut(String, u64)) -> Result<(), String>,
) -> Result<String, String> {
    let mut since = "7d";
    let mut json = false;
    let mut rest = args.iter().map(String::as_str);
    while let Some(arg) = rest.next() {
        match arg {
            "--help" | "-h" => return Ok(HELP.into()),
            "--json" => json = true,
            "--since" => since = rest.next().ok_or("--since needs a duration")?,
            _ => since = arg.strip_prefix("--since=").ok_or_else(|| format!("unknown argument '{arg}'"))?,
        }
    }
    let mut folders = BTreeMap::<String, Counts>::new();
    read(duration(since)?, &mut |folder, saved| {
        let counts = folders.entry(folder).or_default();
        counts.answers += 1;
        counts.tokens_saved += u128::from(saved);
    })?;
    let mut total = Counts::default();
    let repositories = folders.into_iter().map(|(folder, counts)| {
        total.answers += counts.answers;
        total.tokens_saved += counts.tokens_saved;
        Repository { folder, counts }
    }).collect();
    let report = Report { since, repositories, total };
    if json {
        return serde_json::to_string(&report).map_err(|e| e.to_string());
    }
    let mut text = format!(
        "Token savings estimates over {since} (characters / 4 of the files each answer replaced reading, less the answer itself)\n"
    );
    for row in report.repositories {
        let _ = writeln!(text, "{}: {} answers, {} tokens saved", row.folder, row.counts.answers, row.counts.tokens_saved);
    }
    let _ = write!(text, "Total: {} answers, {} tokens saved", report.total.answers, report.total.tokens_saved);
    Ok(text)
}

fn duration(value: &str) -> Result<Duration, String> {
    let invalid = || format!("invalid --since '{value}': expected whole days or hours, such as 7d or 24h");
    let (digits, unit) = value.strip_suffix('d').map(|n| (n, 86400))
        .or_else(|| value.strip_suffix('h').map(|n| (n, 3600))).ok_or_else(invalid)?;
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalid());
    }
    digits.parse::<u64>().ok().and_then(|n| n.checked_mul(unit)).map(Duration::from_secs).ok_or_else(invalid)
}
