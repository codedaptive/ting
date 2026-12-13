//! The `serverInfo` of the `initialize` answer.

use serde_json::{json, Value};

/// `{"name": "ccting", "version": <this crate's version>}`. Ting answers as its own server, never as CodeGraph
/// (server spec rule 0), so a client that registers it as `ccting` sees its tools as `mcp__ccting__*`.
pub fn server_info() -> Value {
    json!({"name": "ccting", "version": env!("CARGO_PKG_VERSION")})
}
