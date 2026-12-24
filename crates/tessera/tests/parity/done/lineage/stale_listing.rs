use serde_json::Value;

use super::split_trailer;

pub fn lists_stale(raw: &str, file: &str) -> bool {
    if file.is_empty() {
        return false;
    }
    match serde_json::from_str::<Value>(split_trailer(raw).0) {
        Ok(answer) if answer.is_object() => {
            let listed = answer["staleFiles"].as_array().is_some_and(|files| files.iter().any(|f| f == file));
            let completeness = &answer["completeness"];
            let stale_reason = completeness["reasons"]
                .as_array()
                .is_some_and(|reasons| reasons.iter().any(|reason| reason["kind"] == "stale"));
            listed && completeness["complete"] == false && stale_reason
        }
        _ => {
            let stale_line = format!("Stale: {file}");
            raw.lines().any(|line| line == stale_line)
                && raw.lines().any(|line| line.starts_with("May be missing edges:"))
        }
    }
}
