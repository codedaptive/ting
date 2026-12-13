//! The JSON-RPC 2.0 error codes the server answers with.

use serde_json::{Value, json};

/// Standard JSON-RPC 2.0 error codes; `as i64` gives the wire value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    /// The line is not JSON.
    ParseError = -32700,
    /// The JSON is not a JSON-RPC 2.0 message.
    InvalidRequest = -32600,
    /// The method is not one the server answers.
    MethodNotFound = -32601,
    /// A `tools/call` names no tool, or one no tool is registered under (`ToolRegistry::get`).
    InvalidParams = -32602,
    /// A tool failed in a way it could not express as an answer.
    InternalError = -32603,
}

/// `{"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message, "data": {"errorName": error_name}}}`.
/// As the fork's relay: the class name rides in `data` so a client tells one failure from another by name
/// (a CLI retries a `LockUnavailableError`) without reading the message.
pub fn error_reply_named(id: Value, code: ErrorCode, message: &str, error_name: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {"code": code as i64, "message": message, "data": {"errorName": error_name}},
    })
}
