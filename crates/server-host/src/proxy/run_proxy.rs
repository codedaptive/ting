use super::{keep_link, DaemonRetry, ProxyLink};
use crate::local_ipc::LocalStream;
use serde_json::{json, Value};
use std::io::BufRead;
use std::sync::Arc;

const LOCAL: [&str; 5] = [
    "ping",
    "tools/list",
    "resources/list",
    "resources/templates/list",
    "prompts/list",
];

pub fn run_proxy(
    link: Arc<ProxyLink>,
    connect: impl Fn() -> Result<LocalStream, String> + Send + 'static,
    retry: Option<DaemonRetry>,
    mut input: impl BufRead,
) -> std::io::Result<()> {
    let connecting = link.clone();
    std::thread::spawn(move || keep_link(&connecting, &connect, retry, &std::thread::sleep));
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        if input.read_until(b'\n', &mut bytes)? == 0 {
            link.close();
            return Ok(());
        }
        let line = String::from_utf8_lossy(&bytes).trim().to_string();
        if line.is_empty() {
            continue;
        }
        let message: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        let method = message.get("method").and_then(Value::as_str).unwrap_or("");
        let id = message.get("id").cloned();
        if method == "initialize" {
            let mut state = link.state.lock().unwrap_or_else(|e| e.into_inner());
            state.init_id = id;
            state.init_line = Some(line.clone());
            drop(state);
            if let Some(reply) = link.local.handle_line(&line) {
                link.write_line(&reply);
            }
            link.route(line);
        } else if LOCAL.contains(&method) {
            if let Some(reply) = link.local.handle_line(&line) {
                link.write_line(&reply);
            }
        } else if let (true, Some(id)) = (method == "server/discover", id) {
            let error = json!({"code": -32601, "message": "Method not found: server/discover"});
            link.write_line(&json!({"jsonrpc": "2.0", "id": id, "error": error}).to_string());
        } else {
            link.route(line);
            link.changed.notify_all();
        }
    }
}
