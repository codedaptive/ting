//! A session served over a line stream: stdio for `serve --mcp`.

use super::Session;
use std::io::{BufRead, Write};

/// Answers each line of `input` with `session.handle_line_with_events`, writing each notification line the request
/// sends ahead of its reply (a routed `init` or `index`'s progress) and then the reply, each plus a newline, to
/// `output`, flushing each at once (the client prints the progress as it arrives and waits for the reply).
/// Requests are answered one at a time, in order. A line that is not UTF-8 is decoded with replacement characters,
/// as the fork's line reader does, so it gets a parse error and the session goes on. Returns `Ok` at the end of
/// `input` (the client closed stdin, which ends the session) and the first read or write error otherwise; a write
/// error on a notification line is returned once the request has been handled, and its reply is not written.
pub fn serve_lines(session: &Session, mut input: impl BufRead, mut output: impl Write) -> std::io::Result<()> {
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        if input.read_until(b'\n', &mut bytes)? == 0 {
            return Ok(());
        }
        let mut failed = None;
        let mut event = |line: &str| {
            if failed.is_none() {
                failed = write_line(&mut output, line).err();
            }
        };
        let reply = session.handle_line_with_events(&String::from_utf8_lossy(&bytes), &mut event);
        if let Some(error) = failed {
            return Err(error);
        }
        if let Some(reply) = reply {
            write_line(&mut output, &reply)?;
        }
    }
}

/// `line` plus a newline, flushed at once.
fn write_line(output: &mut impl Write, line: &str) -> std::io::Result<()> {
    output.write_all(line.as_bytes())?;
    output.write_all(b"\n")?;
    output.flush()
}
