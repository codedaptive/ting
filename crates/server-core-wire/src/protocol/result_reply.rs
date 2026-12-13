//! A JSON-RPC success reply.

use serde_json::{json, Value};

/// `{"jsonrpc": "2.0", "id": id, "result": result}`.
pub fn result_reply(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}
