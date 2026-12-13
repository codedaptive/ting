//! A JSON-RPC error reply.

use super::ErrorCode;
use serde_json::{json, Value};

/// `{"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}`, with no `data` (the fork
/// sends none).
pub fn error_reply(id: Value, code: ErrorCode, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code as i64, "message": message}})
}
