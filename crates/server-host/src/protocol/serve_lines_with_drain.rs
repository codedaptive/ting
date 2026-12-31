use super::Session;
use crate::daemon::TING;
use ::server_core::protocol::{error_reply, ErrorCode};
use serde_json::Value;
use std::io::{self, BufRead, Write};
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread;

pub(crate) fn serve_lines_with_drain(
    session: &Session,
    mut input: impl BufRead,
    mut output: impl Write + Send,
    drain: ccsrv_daemon::Drain,
    stop: Option<&AtomicBool>,
) -> io::Result<()> {
    let connection = drain.on_this_connection();
    let writer = Mutex::new(Some(&mut output));
    let error = OnceLock::new();
    let send = |line: &str| {
        write_serialized(&writer, &error, |out| Some(write_line(out, line)));
    };
    let answer = |bytes: Vec<u8>| {
        let line = String::from_utf8_lossy(&bytes);
        if let Some(reply) = session.handle_line_with_events(&line, &mut &send) {
            send(&reply);
        }
    };
    thread::scope(|scope| loop {
        let Some(bytes) = read_line(&mut input, &error) else { break };
        let Some(guard) = connection.enter() else {
            if let Some(reply) = draining_reply(&String::from_utf8_lossy(&bytes)) {
                send(&reply);
            }
            break;
        };
        let line = String::from_utf8_lossy(&bytes);
        let parallel = is_parallel_request(&line);
        if parallel
            && stop.is_some_and(|flag| {
                write_serialized(&writer, &error, |out| {
                    ccsrv_daemon::answer_stop_request(&line, out, flag)
                })
            })
        {
            break;
        }
        let respond = move || {
            answer(bytes);
            drop(guard);
        };
        if parallel {
            scope.spawn(respond);
        } else {
            respond();
        }
        if connection.is_draining() || error.get().is_some() {
            break;
        }
    });
    error.into_inner().map_or(Ok(()), Err)
}

fn draining_reply(line: &str) -> Option<String> {
    let message: Value = serde_json::from_str(line).unwrap_or_default();
    let refusal = format!("{} server is draining; call again", TING.name);
    message
        .get("id")
        .map(|id| error_reply(id.clone(), ErrorCode::ServerDraining, &refusal).to_string())
}

fn read_line(input: &mut impl BufRead, error: &OnceLock<io::Error>) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    match input.read_until(b'\n', &mut bytes) {
        Ok(0) => None,
        Ok(_) => error.get().is_none().then_some(bytes),
        Err(failure) => {
            let _ = error.set(failure);
            None
        }
    }
}

fn is_parallel_request(line: &str) -> bool {
    let Ok(Value::Object(message)) = serde_json::from_str(line.trim()) else {
        return false;
    };
    message.get("jsonrpc").is_some_and(|v| v == "2.0")
        && message.contains_key("id")
        && matches!(message.get("method"), Some(Value::String(method)) if method != "initialize")
}

fn write_serialized<W: Write>(
    writer: &Mutex<Option<&mut W>>,
    error: &OnceLock<io::Error>,
    write: impl FnOnce(&mut W) -> Option<io::Result<()>>,
) -> bool {
    let mut writer = writer.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(out) = writer.as_deref_mut() else { return true };
    let Some(result) = write(out) else { return false };
    if let Err(failure) = result {
        let _ = error.set(failure);
        *writer = None;
    }
    true
}

fn write_line(output: &mut impl Write, line: &str) -> io::Result<()> {
    output.write_all(line.as_bytes())?;
    output.write_all(b"\n")?;
    output.flush()
}
