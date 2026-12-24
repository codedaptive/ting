use serde_json::Value;

use crate::done::freshness::split_raw;

use super::exit_code;

const TEXT_ONLY: [&str; 1] = ["explore"];
const STATE_LINES: [&str; 3] = ["Index: ", "Folder: ", "Stale: "];
const CEILING_TOKENS: [&str; 4] =
    ["8", "ccvcslibParent", "LINEAGE_LEVEL_CEILING", "crates/shared/src/lineage/lineage_level_ceiling.rs"];

pub fn rule_81_form(command: &str, raw: &str, branches: &[&str]) -> Result<(), String> {
    let code = exit_code(raw).ok_or("no exit line")?;
    let want = match command {
        "status" | "call-status" | "prompt-hook" => "0",
        _ => "1",
    };
    if code != want {
        return Err(format!("exit {code}, want {want}"));
    }
    let stdout = split_raw(raw).stdout;
    if command == "prompt-hook" {
        return if stdout.is_empty() { Ok(()) } else { Err("stdout is not empty".into()) };
    }
    let message = if TEXT_ONLY.contains(&command) { text_message(&stdout)? } else { json_message(&stdout)? };
    let missing: Vec<&str> =
        branches.iter().chain(&CEILING_TOKENS).copied().filter(|token| !message.contains(token)).collect();
    if missing.is_empty() { Ok(()) } else { Err(format!("message lacks {}", missing.join(", "))) }
}

fn text_message(stdout: &[String]) -> Result<String, String> {
    if stdout.iter().all(|line| line.trim().is_empty()) {
        return Err("stdout is empty".into());
    }
    if let Some(line) = stdout.iter().find(|line| STATE_LINES.iter().any(|prefix| line.starts_with(prefix))) {
        return Err(format!("stdout has state line {line}"));
    }
    Ok(stdout.join("\n"))
}

fn json_message(stdout: &[String]) -> Result<String, String> {
    let Ok(Value::Object(object)) = serde_json::from_str(&stdout.join("\n")) else {
        return Err("stdout is not one JSON object".into());
    };
    if object.len() != 1 || !object.contains_key("message") {
        let keys = object.keys().cloned().collect::<Vec<_>>().join(", ");
        return Err(format!("keys [{keys}], want only message"));
    }
    match &object["message"] {
        Value::String(message) => Ok(message.clone()),
        _ => Err("message is not a string".into()),
    }
}
