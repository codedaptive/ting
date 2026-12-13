//! The frame `botlink rpc` sends.

use super::bot_failure::bot_failure;
use super::bot_exit::BotExit;
use super::bot_outcome::BotOutcome;
use serde_json::Value;
use std::io::Read;

/// The most bytes of a frame read from stdin: 4 MiB, mootx01's botLink cap. A producer that never stops
/// must not exhaust memory, and the largest real frame, one `tools/call`, is orders of magnitude smaller.
const MAX_STDIN_FRAME_BYTES: usize = 4 * 1024 * 1024;

/// The `rpc` frame as a JSON object: `given` (from the command line), or else all of `stdin` until it ends.
/// Read and checked before anything connects. A frame that is not a JSON object, a stdin frame over the cap
/// (refused, never cut into a malformed frame) or not UTF-8 is a usage error (exit 64); a failed read exit 1.
pub fn read_rpc_frame(given: Option<&str>, stdin: &mut dyn Read) -> Result<Value, BotOutcome> {
    let text = match given {
        Some(frame) => frame.to_string(),
        None => {
            let mut buf = Vec::new();
            let cap = MAX_STDIN_FRAME_BYTES as u64 + 1;
            stdin.take(cap).read_to_end(&mut buf).map_err(|e| {
                bot_failure(
                    BotExit::Transport,
                    &format!("cannot read the rpc frame from stdin: {e}"),
                )
            })?;
            if buf.len() > MAX_STDIN_FRAME_BYTES {
                let error = format!(
                    "the rpc frame on stdin exceeds the {MAX_STDIN_FRAME_BYTES} byte limit"
                );
                return Err(bot_failure(BotExit::Usage, &error));
            }
            String::from_utf8(buf).map_err(|_| {
                bot_failure(BotExit::Usage, "the rpc frame on stdin is not valid UTF-8")
            })?
        }
    };
    match serde_json::from_str::<Value>(text.trim()) {
        Ok(frame) if frame.is_object() => Ok(frame),
        _ => Err(bot_failure(
            BotExit::Usage,
            "the rpc frame is not a JSON object",
        )),
    }
}
