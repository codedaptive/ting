//! `botlink ping`.

use super::bot_list::bot_list;
use super::bot_exit::BotExit;
use super::bot_outcome::BotOutcome;
use super::bot_transport::BotTransport;
use serde_json::{Map, Value};

/// Liveness and identity, exit 0: `{"ok":true,"transport","endpoint","toolCount","build"}`. The proof of
/// life is the server's `tools/list` answer (`bot_list`), which also gives `toolCount`, the tools this
/// session is shown. `transport`, `endpoint` (the socket path or the HTTP URL) and `build` (the server's
/// release) come from the transport; a field it cannot fill is left out, never invented, as mootx01's botLink
/// does. A failed listing is the outcome as it is (exit 1).
pub fn bot_ping(transport: &mut BotTransport) -> BotOutcome {
    let listed = bot_list(transport);
    if listed.exit != BotExit::Ok {
        return listed;
    }
    let count = listed
        .stdout
        .as_ref()
        .and_then(|v| v.get("tools"))
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let mut payload = Map::new();
    payload.insert("ok".into(), Value::Bool(true));
    payload.insert("transport".into(), Value::String(transport.kind.clone()));
    if let Some(endpoint) = &transport.endpoint {
        payload.insert("endpoint".into(), Value::String(endpoint.clone()));
    }
    payload.insert("toolCount".into(), Value::from(count));
    if let Some(build) = &transport.build {
        payload.insert("build".into(), Value::String(build.clone()));
    }
    BotOutcome {
        stdout: Some(Value::Object(payload)),
        exit: BotExit::Ok,
    }
}
