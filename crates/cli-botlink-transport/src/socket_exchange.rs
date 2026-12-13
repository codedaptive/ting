//! One frame to the machine server's socket, one reply back.

use ::server_host::local_ipc::LocalStream;
use ::server_host::protocol::frame_awaits_reply;
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;

/// Writes `frame` and a newline to `stream` and reads the server's reply. The server answers the lines of a
/// connection one at a time, in order, and sends nothing of its own, so the next line it writes is the reply
/// to this frame, whatever its id. When `last`, the sending side is shut down after the frame: the server
/// ends the session once it has answered, so a frame it does not answer (a notification, or a response)
/// reads end of stream, `Ok(None)`, instead of waiting forever. On Windows the named pipe has no half-close,
/// so the server never sees that end: a last frame it does not answer returns `Ok(None)` at once without
/// reading (`skips_reply_read`), and the caller dropping the stream ends the session. Otherwise end of
/// stream is an error. A reply line that is not JSON is an error. No read timeout: a long tool call is
/// legitimate, and the caller owns its own wait (mootx01's botLink sets an hour for the same reason).
pub fn socket_exchange(
    stream: &mut LocalStream,
    frame: &str,
    last: bool,
) -> Result<Option<Value>, String> {
    let sent = stream
        .write_all(format!("{frame}\n").as_bytes())
        .and_then(|()| stream.flush());
    sent.map_err(|e| format!("cannot send to the Ting server: {e}"))?;
    if last {
        // A peer that has already closed refuses the shutdown; the read below then ends at once anyway.
        let _ = stream.shutdown(Shutdown::Write);
    }
    if skips_reply_read(frame, last, cfg!(windows)) {
        return Ok(None);
    }
    // A reader made per reply and dropped after it: it could swallow bytes past the reply line only if the
    // server wrote a second line for one request, which it never does.
    let mut line = String::new();
    let read = BufReader::new(&mut *stream).read_line(&mut line);
    match read {
        Ok(0) if last => Ok(None),
        Ok(0) => Err("the Ting server closed the connection without a reply".to_string()),
        Ok(_) => serde_json::from_str(line.trim())
            .map(Some)
            .map_err(|_| "the Ting server's reply is not JSON".to_string()),
        Err(e) => Err(format!("cannot read the Ting server's reply: {e}")),
    }
}

/// Whether `socket_exchange` returns `Ok(None)` for `frame` without reading: only for the `last` frame on a
/// connection with no half-close (`no_half_close`, a Windows named pipe), and only when the server writes no
/// reply for it (`frame_awaits_reply`), since nothing would end that read.
pub fn skips_reply_read(frame: &str, last: bool, no_half_close: bool) -> bool {
    last && no_half_close && !frame_awaits_reply(frame)
}
