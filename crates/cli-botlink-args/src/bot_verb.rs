//! The four botLink operations.

use serde_json::Value;

/// One botLink operation, parsed from the command line (`parse_bot_args`).
#[derive(Debug, Clone, PartialEq)]
pub enum BotVerb {
    /// Liveness and identity: the transport, the server's socket, its build and its tool count.
    Ping,
    /// The server's `tools/list` result, every page in one `tools` array.
    List,
    /// One `tools/call` of the tool named `tool` with `arguments`, a JSON object.
    Call { tool: String, arguments: Value },
    /// One raw JSON-RPC frame: the command line's, or None to read it from stdin.
    Rpc { frame: Option<String> },
}
