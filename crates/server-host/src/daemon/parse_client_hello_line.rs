use super::ClientPeers;
use ::server_core::focus::MAX_FOCUS_ENTRIES;
use serde_json::Value;
use std::path::PathBuf;

pub fn parse_client_hello_line(line: &str) -> Option<ClientPeers> {
    let value: Value = serde_json::from_str(line.trim()).ok()?;
    let o = value.as_object()?;
    if o.get("ccting_client").and_then(Value::as_f64) != Some(1.0) {
        return None;
    }
    let pid = u32::try_from(o.get("pid")?.as_u64()?).ok()?;
    let launch_dir = o
        .get("launchDir")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute());
    let focus = o.get("focus").and_then(Value::as_array).and_then(|list| {
        let strings: Option<Vec<String>> =
            list.iter().map(|d| d.as_str().map(String::from)).collect();
        strings.filter(|s| s.len() <= MAX_FOCUS_ENTRIES)
    });
    Some(ClientPeers {
        pid,
        host_pid: o
            .get("hostPid")
            .and_then(Value::as_u64)
            .and_then(|p| u32::try_from(p).ok()),
        launch_dir,
        focus,
        session: o.get("session").and_then(Value::as_str).map(String::from),
        tokens_saved: o.get("tokensSaved").and_then(Value::as_str).map(String::from),
        tools: o.get("tools").and_then(Value::as_str).map(String::from),
        control: o.get("control").and_then(Value::as_f64) == Some(1.0) && !o.contains_key("launchDir"),
    })
}
