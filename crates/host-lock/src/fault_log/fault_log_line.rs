use super::Fault;
use crate::log_file::utc_rfc3339;
use serde_json::json;

pub fn fault_log_line(unix_secs: u64, version: &str, fault: &Fault) -> String {
    format!(
        concat!(
            r#"{{"time":"{}","tool":"ccting","version":{},"reason":"{}","folder":{},"minutes_lost":{:.2}}}"#,
            "\n"
        ),
        utc_rfc3339(unix_secs),
        json!(version),
        fault.reason.word(),
        json!(fault.folder.to_string_lossy()),
        fault.lost.as_secs_f64() / 60.0,
    )
}
