use serde_json::Value;

use crate::done::freshness::split_raw;

use super::exit_code;

pub fn rule_81_form(command: &str, raw: &str) -> Result<(), String> {
    let code = exit_code(raw).ok_or("no exit line")?;
    let allowed: &[&str] = match command {
        "status" | "prompt-hook" => &["0"],
        "call-status" | "call-search" => &["0", "1"],
        _ => &["1"],
    };
    if !allowed.contains(&code) {
        return Err(format!("exit {code}, want {}", allowed.join(" or ")));
    }
    let stdout = split_raw(raw).stdout;
    if command == "prompt-hook" {
        return if stdout.is_empty() { Ok(()) } else { Err("stdout is not empty".into()) };
    }
    let Ok(Value::Object(object)) = serde_json::from_str(&stdout.join("\n")) else {
        return Err("stdout is not one JSON object".into());
    };
    if object.len() != 1 || !object.contains_key("message") {
        let keys = object.keys().cloned().collect::<Vec<_>>().join(", ");
        return Err(format!("keys [{keys}], want only message"));
    }
    if !object["message"].is_string() {
        return Err("message is not a string".into());
    }
    Ok(())
}
