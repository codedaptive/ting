//! A JSON-RPC request botLink builds itself.

use serde_json::{json, Value};

/// One JSON-RPC 2.0 request line: `id`, `method` and `params`, compact (no newline).
pub fn bot_frame(id: u64, method: &str, params: Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
}
