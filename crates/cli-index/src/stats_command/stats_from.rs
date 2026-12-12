use serde_json::{json, Value};
use server_core::savings::{unix_from_rfc3339, utc_rfc3339};
use std::collections::BTreeMap;

pub fn stats_from(log: &str, since_unix: u64, until_unix: u64) -> Value {
    let mut counts = BTreeMap::<String, (u64, u64)>::new();
    let (mut answers, mut tokens) = (0, 0_u64);
    for (time, folder, saved) in log.lines().filter_map(record) {
        if !(since_unix..until_unix).contains(&time) {
            continue;
        }
        let entry = counts.entry(folder).or_default();
        entry.0 += 1;
        entry.1 = entry.1.saturating_add(saved);
        answers += 1;
        tokens = tokens.saturating_add(saved);
    }
    let repositories: Vec<_> = counts.into_iter().map(|(folder, (answers, saved))| {
        json!({"folder": folder, "answers": answers, "tokens_saved": saved})
    }).collect();
    json!({
        "since": utc_rfc3339(since_unix),
        "repositories": repositories,
        "total": {"answers": answers, "tokens_saved": tokens},
    })
}

fn record(line: &str) -> Option<(u64, String, u64)> {
    let value: Value = serde_json::from_str(line).ok()?;
    let time = unix_from_rfc3339(value["time"].as_str()?)?;
    let folder = value["folder"].as_str()?;
    let baseline = value["baseline_tokens"].as_u64()?;
    let output = value["output_tokens"].as_u64()?;
    Some((time, folder.to_owned(), baseline.saturating_sub(output)))
}
