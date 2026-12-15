//! Reading one line as a client hello.

use super::ClientPeers;
use ::session_focus::focus::MAX_FOCUS_ENTRIES;
use serde_json::Value;
use std::path::PathBuf;

/// The peers in `line` when it is a client hello (a JSON object with `ccting_client: 1` and a numeric
/// `pid`), or None, in which case the caller treats the line as the client's first JSON-RPC message. As the
/// fork's `parseClientHelloLine`: a `launchDir` that is not an absolute path reads as absent (no anchor rather
/// than one on a relative path); `focus` is kept only as an array of at most `MAX_FOCUS_ENTRIES` strings and
/// `tools` only as a string, any other shape leaving it absent, as if the hello had not sent it. `control` is
/// true only when the hello's `control` is the number 1 and it has no `launchDir` key, whatever that key holds.
pub fn parse_client_hello_line(line: &str) -> Option<ClientPeers> {
    let value: Value = serde_json::from_str(line.trim()).ok()?;
    let o = value.as_object()?;
    if o.get("ccting_client").and_then(Value::as_f64) != Some(1.0) {
        return None;
    }
    let pid = u32::try_from(o.get("pid")?.as_u64()?).ok()?;
    let launch_dir = o.get("launchDir").and_then(Value::as_str).map(PathBuf::from).filter(|p| p.is_absolute());
    let focus = o.get("focus").and_then(Value::as_array).and_then(|list| {
        let strings: Option<Vec<String>> = list.iter().map(|d| d.as_str().map(String::from)).collect();
        strings.filter(|s| s.len() <= MAX_FOCUS_ENTRIES)
    });
    Some(ClientPeers {
        pid,
        host_pid: o.get("hostPid").and_then(Value::as_u64).and_then(|p| u32::try_from(p).ok()),
        launch_dir,
        focus,
        tools: o.get("tools").and_then(Value::as_str).map(String::from),
        session: o.get("session").and_then(Value::as_str).map(String::from),
        savings_line: o.get("savingsLine").and_then(Value::as_bool) == Some(true),
        control: o.get("control").and_then(Value::as_f64) == Some(1.0) && !o.contains_key("launchDir"),
    })
}
