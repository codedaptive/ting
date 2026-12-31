use super::utc_rfc3339;
use serde_json::json;
use std::path::Path;

pub fn savings_log_line(
    unix_secs: u64,
    folder: &Path,
    verb: &str,
    output_tokens: u64,
    baseline_tokens: u64,
    session: &str,
) -> String {
    let record = json!({
        "time": utc_rfc3339(unix_secs),
        "folder": folder.to_string_lossy(),
        "verb": verb,
        "output_tokens": output_tokens,
        "baseline_tokens": baseline_tokens,
        "session": session,
    });
    format!("{record}\n")
}
