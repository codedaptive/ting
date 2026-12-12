use super::{help, parse_stats_args, stats_from};
use crate::index_support::format_number;
use serde_json::Value;
use server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall};
use std::fmt::Write;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct StatsCliCommand;

impl CliCommand for StatsCliCommand {
    fn picks_its_own_index(&self) -> bool {
        true
    }

    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        match report(call) {
            Ok(stdout) => CliCommandAnswer { stdout, ..Default::default() },
            Err(message) => CliCommandAnswer {
                stderr: format!("{message}\n"),
                exit_code: 1,
                ..Default::default()
            },
        }
    }
}

fn report(call: &CliCommandCall<'_>) -> Result<String, String> {
    let Some((seconds, json)) = parse_stats_args(&call.request.args)? else {
        return Ok(help());
    };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let mut log = String::new();
    if let Some(dir) = call.savings.as_ref().and_then(|s| s.state_dir.as_ref()) {
        for name in ["savings.jsonl.1", "savings.jsonl"] {
            if let Ok(bytes) = fs::read(dir.join(name)) {
                for line in bytes.split(|b| *b == b'\n').filter_map(|line| std::str::from_utf8(line).ok()) {
                    log.push_str(line);
                    log.push('\n');
                }
            }
        }
    }
    let stats = stats_from(&log, now.saturating_sub(seconds), now);
    if json {
        return Ok(format!("{stats:#}\n"));
    }
    let since = stats["since"].as_str().unwrap_or_default();
    let mut text = format!("Tokens saved (estimates) since {since}:\n");
    for row in stats["repositories"].as_array().into_iter().flatten() {
        write_row(&mut text, row["folder"].as_str().unwrap_or_default(), row);
    }
    write_row(&mut text, "total", &stats["total"]);
    text.push_str("Estimates: characters / 4 of the files an answer replaced reading, less the answer itself.\n");
    Ok(text)
}

fn write_row(text: &mut String, label: &str, row: &Value) {
    let saved = row["tokens_saved"].as_u64().unwrap_or_default();
    let grouped = usize::try_from(saved).map(format_number).unwrap_or_else(|_| saved.to_string());
    let _ = writeln!(text, "  {label}  {} answers  ≈ {grouped} tokens", row["answers"]);
}
