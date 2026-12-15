//! `Session::dispatch`: the reply to one JSON-RPC message by its method.

use ::server_core_wire::protocol::error_reply;
use ::server_core_wire::protocol::error_reply_named;
use ::server_core_wire::protocol::result_reply;
use ::server_core_wire::protocol::server_info;
use ::server_core_wire::protocol::ErrorCode;
use super::Session;
use ::server_core_wire::protocol::PROTOCOL_VERSION;
use ::server_core_wire::instructions::SERVER_INSTRUCTIONS;
use serde_json::{json, Value};

impl Session {
    /// The reply to `method`, or None for a notification (`id` None) and for `initialized`. As the fork's
    /// session: `initialize` resolves no root and opens nothing (clients time out a slow handshake, and the
    /// session has no default project), so `rootUri` and the like are ignored; the probes some clients send on
    /// connect (`resources/list`, `resources/templates/list`, `prompts/list`) get empty lists rather than a
    /// method-not-found error their logs would show as a failure. A `tools/call` is guarded by the session's own
    /// anchor and never carries a CLI index root. `ccting/releaseProject` (`release_project`),
    /// `ccting/indexWrite` (`index_write`, a CLI's sync, seed, init, index or uninit routed to the builder),
    /// `ccting/projectRegister` (`project_register`, a CLI's `project register` routed to the builder),
    /// `ccting/cliToolCall` (`cli_tool_call`, a CLI command's tool call carrying the index root it picked) and
    /// `ccting/cliCommand` (`cli_command`, a CLI-only command the server answers with its output and exit code)
    /// are the server's own control requests, not MCP tool calls, and never in `tools/list`; the last four are
    /// answered only on the CLI's control connection. An error of the last four that has a name carries it in
    /// `data.errorName`. Only `index_write` is handed `events`, the sink for the notification lines it sends ahead
    /// of its reply.
    pub(super) fn dispatch(
        &self,
        method: &str,
        id: Option<Value>,
        params: Option<&Value>,
        events: &mut dyn FnMut(&str),
    ) -> Option<Value> {
        let id = id?;
        let result = match method {
            "initialize" => json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {"tools": {}},
                "serverInfo": server_info(),
                "instructions": SERVER_INSTRUCTIONS.as_str(),
            }),
            "initialized" => return None,
            "ping" => json!({}),
            "resources/list" => json!({"resources": []}),
            "resources/templates/list" => json!({"resourceTemplates": []}),
            "prompts/list" => json!({"prompts": []}),
            "tools/list" => {
                json!({"tools": self.engine.registry.listed_definitions(&self.allowlist)})
            }
            "tools/call" => match self.tools_call(params, self.anchor.as_ref(), None, None, None) {
                Ok(result) => result,
                Err((code, message)) => return Some(error_reply(id, code, &message)),
            },
            "ccting/cliToolCall" => match self.cli_tool_call(params) {
                Ok(result) => result,
                Err(error) => return Some(named_error_reply(id, error)),
            },
            "ccting/cliCommand" => match self.cli_command(params) {
                Ok(result) => result,
                Err(error) => return Some(named_error_reply(id, error)),
            },
            "ccting/releaseProject" => match self.release_project(params) {
                Ok(result) => result,
                Err((code, message)) => return Some(error_reply(id, code, &message)),
            },
            "ccting/indexWrite" => match self.index_write(params, events) {
                Ok(result) => result,
                Err(error) => return Some(named_error_reply(id, error)),
            },
            "ccting/projectRegister" => match self.project_register(params) {
                Ok(result) => result,
                Err(error) => return Some(named_error_reply(id, error)),
            },
            other => {
                let message = format!("Method not found: {other}");
                return Some(error_reply(id, ErrorCode::MethodNotFound, &message));
            }
        };
        Some(result_reply(id, result))
    }
}

/// The error reply for `(code, message, name)`: named in `data.errorName` when `name` is Some.
fn named_error_reply(id: Value, (code, message, name): (ErrorCode, String, Option<&'static str>)) -> Value {
    match name {
        Some(name) => error_reply_named(id, code, &message, name),
        None => error_reply(id, code, &message),
    }
}
