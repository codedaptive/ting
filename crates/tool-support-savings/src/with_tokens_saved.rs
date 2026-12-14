//! `with_tokens_saved`: a tool's result with its tokens-saved line or JSON `saved` object.

use std::path::Path;

use serde_json::Value;
use tool_protocol::ToolResult;
use tool_protocol::SavingsSession;

use crate::count_tokens_saved::count_tokens_saved;

/// `result` with its tokens-saved estimate (`count_tokens_saved` over `files`, answered from `root` by `verb`), which
/// records it once. An `is_error` result counts no files. When `json` and the first content item is a JSON object,
/// `saved` is added as the object's last key and the item re-serialized pretty; X is that object without `saved`, and
/// no line is added. Otherwise X is every content item's text, and a text answer (`json` false) whose estimate has a
/// line gets it as the first line of its first content item; a JSON answer whose first item is not an object (a
/// guidance text) is left as it is.
pub fn with_tokens_saved(
    mut result: ToolResult,
    sources: Option<&dyn source_api::SourceRead>,
    root: &Path,
    files: &[String],
    verb: &str,
    json: bool,
    savings: Option<&dyn SavingsSession>,
) -> ToolResult {
    let files = if result.is_error { &[] } else { files };
    let object = result
        .content
        .first()
        .filter(|_| json)
        .and_then(|item| serde_json::from_str::<Value>(&item.text).ok())
        .filter(Value::is_object);
    if let Some(mut object) = object {
        let counted = count_tokens_saved(sources, root, files, &format!("{object:#}"), verb, savings);
        object["saved"] = counted.saved;
        result.content[0].text = format!("{object:#}");
        return result;
    }
    let output: String = result.content.iter().map(|item| item.text.as_str()).collect();
    let counted = count_tokens_saved(sources, root, files, &output, verb, savings);
    if let (false, Some(line), Some(first)) = (json, counted.line, result.content.first_mut()) {
        first.text = format!("{line}\n{}", first.text);
    }
    result
}
