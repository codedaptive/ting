//! `handle_parse_check`: A3's answer from the call's arguments and the project's language mappings.

use super::parse_check_json;
use ::tool_protocol::ToolResult;
use tool_support_arguments::{error_result, required_string};
use serde_json::{Map, Value};
use std::path::Path;

/// Checks `content` as the text of `path` and answers `parse_check_json`'s JSON. `path` must be a non-empty
/// string of at most 10,000 UTF-16 units (`required_string`'s bound); `content` any string, empty included, with no
/// length bound. With a `root`, the language is detected as the indexer detects it: with the extension mappings of
/// the ccting.json at `root` and `root` as the project directory. With none, it is detected from `path` and
/// `content` alone. `projectPath` is not read here: the caller picks `root` from it.
pub fn handle_parse_check(args: &Map<String, Value>, root: Option<(&Path, &dyn source_api::SourceAccess)>) -> ToolResult {
    let path = match required_string(args, "path") {
        Ok(path) => path,
        Err(refusal) => return refusal,
    };
    let Some(Value::String(content)) = args.get("content") else {
        return error_result("content must be a string");
    };
    let answer = match root {
        Some((root, settings)) => {
            let overrides = settings.load_scan_config(root).overrides;
            extract_check::parse_check(path, content, Some(&overrides), Some((root, settings)))
        }
        None => extract_check::parse_check(path, content, None, None),
    };
    ToolResult::text(parse_check_json(&answer).to_string())
}
