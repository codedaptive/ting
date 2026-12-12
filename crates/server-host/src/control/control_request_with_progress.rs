use super::reach_or_start_server;
use super::reply_outcome::reply_outcome;
use super::ControlFailure;
use crate::proxy::{PingCheck, PingClock};
use ::builder::BuildProgress;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

const CLOSED_EARLY: &str = "the Ting server closed the connection before answering";
const WRITE_EVENT: &str = "ccting/indexWriteEvent";
const PING_EVERY: Duration = Duration::from_secs(10);

pub(super) fn control_request_with_progress(
    state_dir: &Path,
    method: &str,
    id: &str,
    params: Value,
    print_notices: bool,
    progress: &mut dyn FnMut(BuildProgress),
) -> Result<Value, ControlFailure> {
    let version = env!("CARGO_PKG_VERSION");
    let hello = json!({"ccting_client": 1, "control": 1, "pid": std::process::id(), "hostPid": null, "tools": ""});
    let stream = reach_or_start_server(state_dir, version, &hello.to_string(), print_notices)
        .map_err(|failure| ControlFailure::Failed(failure.to_string()))?;
    let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
    let reply = std::thread::scope(|scope| {
        let (send, lines) = mpsc::sync_channel(1);
        let reader = BufReader::new(&stream);
        scope.spawn(move || {
            for line in reader.lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        let result = reply_with_progress(lines, &stream, &request, id, progress, PING_EVERY);
        let _ = stream.shutdown(Shutdown::Read);
        result
    })
    .map_err(ControlFailure::Failed)?;
    reply_outcome(reply)
}

pub(super) fn reply_with_progress(
    lines: Receiver<String>,
    mut writer: impl Write,
    request: &Value,
    id: &str,
    progress: &mut dyn FnMut(BuildProgress),
    ping_every: Duration,
) -> Result<Value, String> {
    let mut send = |message: &str| {
        writeln!(writer, "{message}").and_then(|()| writer.flush()).map_err(|_| CLOSED_EARLY.to_owned())
    };
    send(&request.to_string())?;
    let mut clock = PingClock::new(ping_every, Instant::now());
    loop {
        let wait = match clock.check(Instant::now()) {
            PingCheck::Wait(wait) => wait,
            PingCheck::Send(line) => {
                send(&line)?;
                continue;
            }
            PingCheck::Silent(reason) => return Err(reason),
        };
        let line = match lines.recv_timeout(wait) {
            Ok(line) => line,
            Err(RecvTimeoutError::Disconnected) => return Err(CLOSED_EARLY.to_owned()),
            Err(RecvTimeoutError::Timeout) => continue,
        };
        clock.heard(Instant::now());
        let message: Value = serde_json::from_str(&line).map_err(|_| CLOSED_EARLY.to_owned())?;
        if message.get("id").and_then(Value::as_str) == Some(id) {
            return Ok(message);
        }
        if let Some(report) = progress_report(&message) {
            progress(report);
        }
    }
}

fn progress_report(message: &Value) -> Option<BuildProgress> {
    if message.get("method").and_then(Value::as_str) != Some(WRITE_EVENT) {
        return None;
    }
    let event = message.get("params")?.get("event")?;
    if event.get("kind").and_then(Value::as_str) != Some("progress") {
        return None;
    }
    serde_json::from_value(event.get("progress")?.clone()).ok()
}
