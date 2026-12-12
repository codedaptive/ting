use ::server_core::protocol::error_reply;
use ::server_core::protocol::error_reply_named;
use ::server_core::protocol::result_reply;
use ::server_core::protocol::server_info;
use ::server_core::protocol::ErrorCode;
use super::Session;
use ::server_core::protocol::PROTOCOL_VERSION;
use ::server_core::instructions::SERVER_INSTRUCTIONS;
use serde_json::{json, Value};

impl Session {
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
            "tools/call" => match self.tools_call(
                params, self.anchor.as_ref(), None, None, None,
                &self.savings(&|name| std::env::var(name).ok(), ::shared::sensitive_path::real_home().as_deref()),
            ) {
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

fn named_error_reply(id: Value, (code, message, name): (ErrorCode, String, Option<&'static str>)) -> Value {
    match name {
        Some(name) => error_reply_named(id, code, &message, name),
        None => error_reply(id, code, &message),
    }
}
