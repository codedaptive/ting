use super::Session;
use serde_json::Value;
use std::io::{self, BufRead, Write};
use std::sync::{Condvar, Mutex, OnceLock, PoisonError};
use std::thread;

const MAX_IN_FLIGHT: usize = 16;

pub fn serve_lines(
    session: &Session,
    mut input: impl BufRead,
    output: impl Write + Send,
) -> io::Result<()> {
    let mut output = output;
    let writer = Mutex::new(Some(&mut output));
    let error = OnceLock::new();
    let slots = Slots::default();
    let answer = |bytes: Vec<u8>| {
        let mut send = |line: &str| {
            let mut writer = writer.lock().unwrap_or_else(PoisonError::into_inner);
            let Some(out) = writer.as_mut() else { return };
            if let Err(failure) = write_line(out, line) {
                let _ = error.set(failure);
                *writer = None;
            }
        };
        let line = String::from_utf8_lossy(&bytes);
        if let Some(reply) = session.handle_line_with_events(&line, &mut send) {
            send(&reply);
        }
    };
    thread::scope(|scope| loop {
        let slot = slots.acquire();
        if error.get().is_some() {
            break;
        }
        let mut bytes = Vec::new();
        match input.read_until(b'\n', &mut bytes) {
            Ok(0) => break,
            Err(failure) => {
                let _ = error.set(failure);
                break;
            }
            Ok(_) if error.get().is_some() => break,
            Ok(_) => {}
        }
        if is_parallel_request(&String::from_utf8_lossy(&bytes)) {
            scope.spawn(move || {
                answer(bytes);
                drop(slot);
            });
        } else {
            answer(bytes);
        }
    });
    error.into_inner().map_or(Ok(()), Err)
}

fn is_parallel_request(line: &str) -> bool {
    let Ok(Value::Object(message)) = serde_json::from_str(line.trim()) else {
        return false;
    };
    message.get("jsonrpc").is_some_and(|v| v == "2.0")
        && message.contains_key("id")
        && matches!(message.get("method"), Some(Value::String(method)) if method != "initialize")
}

fn write_line(output: &mut impl Write, line: &str) -> io::Result<()> {
    output.write_all(line.as_bytes())?;
    output.write_all(b"\n")?;
    output.flush()
}

#[derive(Default)]
struct Slots {
    active: Mutex<usize>,
    available: Condvar,
}

struct Slot<'a>(&'a Slots);

impl Slots {
    fn acquire(&self) -> Slot<'_> {
        let active = self.active.lock().unwrap_or_else(PoisonError::into_inner);
        let mut active = self
            .available
            .wait_while(active, |count| *count == MAX_IN_FLIGHT)
            .unwrap_or_else(PoisonError::into_inner);
        *active += 1;
        Slot(self)
    }
}

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        *self.0.active.lock().unwrap_or_else(PoisonError::into_inner) -= 1;
        self.0.available.notify_one();
    }
}
