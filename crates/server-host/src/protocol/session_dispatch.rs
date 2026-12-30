use super::not_ready_fault::not_ready_fault;
use super::{log_call_step, CallReadiness, Session};
use ::server_core::deadline::{Clock, SystemClock};
use std::time::Instant;
use crate::maintenance::wall_clock_ms;
use ::server_core::instructions::SERVER_INSTRUCTIONS;
use ::server_core::protocol::{
    error_reply, error_reply_named, result_reply, server_info, ErrorCode, PROTOCOL_VERSION,
};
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
        if method == "ping" {
            return Some(result_reply(id, json!({})));
        }
        let log = |step: &str| {
            log_call_step(
                &mut std::io::stderr(),
                i64::try_from(wall_clock_ms()).unwrap_or(i64::MAX),
                &id,
                received,
                method,
                step,
            );
        };
        let received = SystemClock.now();
        let mut readiness = CallReadiness::Ready;
        log("received");
        let reply = self.request_reply(method, id.clone(), params, events, &log, received, &mut readiness);
        if let Some(faults) = &self.engine.fault_log {
            not_ready_fault(readiness, SystemClock.now().saturating_duration_since(received), faults.as_ref());
        }
        log("answer");
        reply
    }

    fn request_reply(
        &self,
        method: &str,
        id: Value,
        params: Option<&Value>,
        events: &mut dyn FnMut(&str),
        log: &dyn Fn(&str),
        received: Instant,
        readiness: &mut CallReadiness,
    ) -> Option<Value> {
        let result = match method {
            "initialize" => json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {"tools": {}},
                "serverInfo": server_info(),
                "instructions": SERVER_INSTRUCTIONS.as_str(),
            }),
            "initialized" => return None,
            "resources/list" => json!({"resources": []}),
            "resources/templates/list" => json!({"resourceTemplates": []}),
            "prompts/list" => json!({"prompts": []}),
            "tools/list" => {
                json!({"tools": self.engine.registry.listed_definitions(&self.allowlist)})
            }
            "tools/call" => match self.tools_call(
                params,
                self.anchor.as_ref(),
                None,
                None,
                None,
                readiness,
                &self.savings(&|name| std::env::var(name).ok()),
                &id,
                received,
            ) {
                Ok(result) => result,
                Err((code, message)) => return Some(error_reply(id, code, &message)),
            },
            _ => return Some(self.control_reply(method, id, params, events, log, received, readiness)),
        };
        Some(result_reply(id, result))
    }

    fn control_reply(
        &self,
        method: &str,
        id: Value,
        params: Option<&Value>,
        events: &mut dyn FnMut(&str),
        log: &dyn Fn(&str),
        received: Instant,
        readiness: &mut CallReadiness,
    ) -> Value {
        let result = match method {
            "ccting/cliToolCall" => self.cli_tool_call(params, log, readiness, &id),
            "ccting/cliCommand" => return command_reply(self.cli_command(params, received, readiness, &id), id),
            "ccting/releaseProject" => self
                .release_project(params)
                .map_err(|(code, message)| (code, message, None)),
            "ccting/indexWrite" => self.index_write(params, events).inspect(|reply| {
                if reply["result"]["building"] == true {
                    if let Some(root) = params.and_then(|p| p["root"].as_str()) {
                        *readiness = CallReadiness::Building(root.into());
                    }
                }
            }),
            "ccting/projectRegister" => self.project_register(params),
            other => {
                let message = format!("Method not found: {other}");
                return error_reply(id, ErrorCode::MethodNotFound, &message);
            }
        };
        match result {
            Ok(value) => result_reply(id, value),
            Err((code, message, Some(name))) => error_reply_named(id, code, &message, name),
            Err((code, message, None)) => error_reply(id, code, &message),
        }
    }
}

fn command_reply(result: Result<Value, (ErrorCode, String, Option<Value>)>, id: Value) -> Value {
    match result {
        Ok(value) => result_reply(id, value),
        Err((code, message, data)) => {
            let mut reply = error_reply(id, code, &message);
            if let Some(data) = data {
                reply["error"]["data"] = data;
            }
            reply
        }
    }
}
