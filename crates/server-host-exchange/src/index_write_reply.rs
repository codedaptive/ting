//! `index_write_reply`: one `ccting/indexWrite` request on a connection whose server hello has been read.

use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::Path;

/// Sends the fork's control-client hello (`control: 1` and no launch directory: the CLI's control connection,
/// not a session; both the fork's server and this one accept index writes only on it) and one `ccting/indexWrite`
/// `{op, root, folder}` request with id `op` on `writer` (`folder`, the CLI's raw `CCTING_DIR`, left out when
/// None), then reads `reader` until the reply with that id, skipping
/// notifications (`ccting/indexWriteEvent`) and other ids, and returns it. No timeout: the builder queues the
/// write behind its other work and answers when done. None when the write fails, or the connection ends or sends
/// what is not JSON before the reply.
pub fn index_write_reply(
    reader: impl BufRead,
    mut writer: impl Write,
    op: &str,
    root: &Path,
    folder: Option<&str>,
) -> Option<Value> {
    let hello = json!({"ccting_client": 1, "control": 1, "pid": std::process::id(), "hostPid": null});
    let mut params = json!({"op": op, "root": root});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    let request = json!({"jsonrpc": "2.0", "id": op, "method": "ccting/indexWrite", "params": params});
    writeln!(writer, "{hello}\n{request}").and_then(|()| writer.flush()).ok()?;
    for line in reader.lines() {
        let reply = serde_json::from_str::<Value>(&line.ok()?).ok()?;
        if reply.get("id").and_then(Value::as_str) == Some(op) {
            return Some(reply);
        }
    }
    None
}
