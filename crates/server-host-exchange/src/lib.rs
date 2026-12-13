//! Exchange one CLI request over a connected stream, forwarding progress before the answer.

mod control_failure;
mod index_write_reply;
mod routed_write_result;

use index_data::IndexProgress;
pub use control_failure::ControlFailure;
pub use index_write_reply::index_write_reply;
pub use routed_write_result::{routed_write_result, sync_reply_answer};
use serde_json::{json, Value};
use server_core_wire::protocol::NOT_INITIALIZED;
use std::io::{BufRead, Write};

/// The failure when the connection ends, or sends what is not JSON, before the request's reply.
const CLOSED_EARLY: &str = "the Ting server closed the connection before answering";

/// The notification that carries a write's event, as the fork streams it before the reply.
const WRITE_EVENT: &str = "ccting/indexWriteEvent";

/// Send a request and wait for its matching reply, reporting progress as it arrives.
/// A malformed message or an early close fails the exchange. A missing index has its own error.
pub fn exchange(
    reader: impl BufRead,
    writer: impl Write,
    method: &str,
    id: &str,
    params: Value,
    progress: &mut dyn FnMut(IndexProgress),
) -> Result<Value, ControlFailure> {
    let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
    let reply = reply_with_progress(reader, writer, &request, id, progress)
        .ok_or_else(|| ControlFailure::Failed(CLOSED_EARLY.to_string()))?;
    reply_outcome(reply)
}

/// Sends `request` on `writer`, then reads `reader` until the reply with `id`. Each `ccting/indexWriteEvent`
/// whose `params.event` is `{kind: "progress", progress}` with a `progress` that reads as a `IndexProgress` goes to
/// `progress` as it arrives; every other notification, event and id is skipped. None when the write fails, or the
/// connection ends or sends what is not JSON before the reply.
fn reply_with_progress(
    reader: impl BufRead,
    mut writer: impl Write,
    request: &Value,
    id: &str,
    progress: &mut dyn FnMut(IndexProgress),
) -> Option<Value> {
    writeln!(writer, "{request}").and_then(|()| writer.flush()).ok()?;
    for line in reader.lines() {
        let message = serde_json::from_str::<Value>(&line.ok()?).ok()?;
        if message.get("id").and_then(Value::as_str) == Some(id) {
            return Some(message);
        }
        if let Some(report) = progress_report(&message) {
            progress(report);
        }
    }
    None
}

/// The progress report `message` carries, when it is a write event of kind `progress` that reads.
fn progress_report(message: &Value) -> Option<IndexProgress> {
    if message.get("method").and_then(Value::as_str) != Some(WRITE_EVENT) {
        return None;
    }
    let event = message.get("params")?.get("event")?;
    if event.get("kind").and_then(Value::as_str) != Some("progress") {
        return None;
    }
    serde_json::from_value(event.get("progress")?.clone()).ok()
}

/// A reply's `result` (null when it has none), or its error: `NotInitialized` when `data.errorName` is
/// `NOT_INITIALIZED`, else `Failed` with the error's message.
fn reply_outcome(mut reply: Value) -> Result<Value, ControlFailure> {
    let Some(error) = reply.get("error") else {
        return Ok(reply["result"].take());
    };
    if error["data"]["errorName"] == NOT_INITIALIZED {
        return Err(ControlFailure::NotInitialized);
    }
    Err(ControlFailure::Failed(error["message"].as_str().unwrap_or_default().to_string()))
}
