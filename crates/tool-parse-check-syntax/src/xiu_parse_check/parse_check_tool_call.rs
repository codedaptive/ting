//! `Tool` methods: `handle_parse_check` on the call's arguments, from the root `admit_call_root` admits.

use super::{handle_parse_check, parse_check_definition, parse_check_tool::ParseCheckTool};
use ::tool_protocol::{SessionCall, Tool, ToolCall, ToolResult};
use shared_paths::sensitive_path::validate_project_path;
use tool_support_registry::admit_call_root;
use serde_json::Value;
use std::path::Path;

impl<S: source_api::SourceSettings + Send + Sync> Tool for ParseCheckTool<S> {
    fn name(&self) -> &str {
        "parse_check"
    }

    fn definition(&self) -> Value {
        parse_check_definition()
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        Ok(answer(&self.0, call, false, None))
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        Ok(answer(&self.0, call, session.has_builder, session.cli_index_root))
    }
}

/// The check from the admitted root (`projectPath` itself when no index is found: the check reads the project's
/// ccting.json and, for a JSON file in a Shopify theme folder, the theme markers under it, no index), or the
/// root's refusal.
fn answer(settings: &dyn source_api::SourceSettings, call: &ToolCall, has_builder: bool, cli_index_root: Option<&Path>) -> ToolResult {
    match admit_call_root(
        call,
        has_builder,
        cli_index_root,
        Some(&call.project_path),
        &[],
        validate_project_path,
    ) {
        Ok(root) => handle_parse_check(&call.args, root.as_deref().map(|path| (path, settings))),
        Err(refusal) => refusal,
    }
}
