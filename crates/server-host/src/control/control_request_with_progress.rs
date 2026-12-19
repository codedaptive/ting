use super::{process_fault_log, reach_or_start_server, unreachable_fault};
use ::host_lock::fault_log::FAULT_LOG_ENV;
use super::reply_outcome::reply_outcome;
use super::ControlFailure;
use crate::proxy::HeldPort;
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
    let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
    let unreachable = |elapsed| {
        let log = process_fault_log(std::env::var(FAULT_LOG_ENV).ok().as_deref(), state_dir);
        let params = &request["params"];
        let root = params.get("root").or_else(|| params.get("start")).and_then(Value::as_str);
        unreachable_fault(log.as_ref(), state_dir, root.map(Path::new), false, elapsed);
    };
    let started = Instant::now();
    let stream = reach_or_start_server(state_dir, version, &hello.to_string(), print_notices, HeldPort::RetrySocket)
        .map_err(|failure| {
            unreachable(started.elapsed());
            ControlFailure::Failed(failure.to_string())
        })?;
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
        let result = reply_with_progress(lines, &stream, &request, id, progress, PING_EVERY, unreachable);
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
    unreachable: impl FnOnce(Duration),
) -> Result<Value, String> {
    let mut send = |message: &Value| {
        writeln!(writer, "{message}").and_then(|()| writer.flush()).map_err(|_| CLOSED_EARLY.to_owned())
    };
    send(request)?;
    let mut due = Instant::now() + ping_every;
    let mut unanswered = false;
    let mut sequence = 0_u64;
    loop {
        let wait = due.saturating_duration_since(Instant::now());
        match lines.recv_timeout(wait) {
            Ok(line) => {
                let message: Value = serde_json::from_str(&line).map_err(|_| CLOSED_EARLY.to_owned())?;
                if message.get("id").and_then(Value::as_str) == Some(id) {
                    return Ok(message);
                }
                if let Some(report) = progress_report(&message) {
                    progress(report);
                }
                if Instant::now() < due {
                    unanswered = false;
                    continue;
                }
            }
            Err(RecvTimeoutError::Disconnected) => return Err(CLOSED_EARLY.to_owned()),
            Err(RecvTimeoutError::Timeout) if unanswered => {
                unreachable(ping_every + due.elapsed());
                return Err(format!("the Ting server stopped answering pings for {ping_every:?}"));
            }
            Err(RecvTimeoutError::Timeout) => {}
        }
        sequence += 1;
        send(&json!({"jsonrpc":"2.0", "id":format!("ccting-ping-{sequence}"), "method":"ping"}))?;
        unanswered = true;
        due = Instant::now() + ping_every;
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
