
use super::super::write_tool_form_result::write_tool_form_result;
use ::server_core::protocol::{ToolContent, ToolResult};
use ::tool_support::folder::PARTIAL_INDEX_SIGN;
use serde_json::Value;
use std::io::Write;

pub(crate) fn write_xiu_answer(
    result: &ToolResult,
    json: bool,
    render: &dyn Fn(&Value) -> String,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let (items, sign) = match result.content.split_last() {
        Some((last, rest)) if last.text == PARTIAL_INDEX_SIGN => (rest, Some(last)),
        _ => (result.content.as_slice(), None),
    };
    let text: String = items.iter().map(|content| content.text.as_str()).collect();
    if result.is_error || text.starts_with('✗') {
        return write_tool_form_result(result, json, out, err);
    }
    let mut shown = match serde_json::from_str::<Value>(&text) {
        Ok(answer) if !json => render(&answer),
        _ => text,
    };
    if !shown.ends_with('\n') {
        shown.push('\n');
    }
    let content = std::iter::once(ToolContent { kind: "text".into(), text: shown }).chain(sign.cloned()).collect();
    write_tool_form_result(&ToolResult { content, ..Default::default() }, json, out, err)
}
