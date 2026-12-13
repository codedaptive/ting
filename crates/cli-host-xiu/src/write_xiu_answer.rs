//! `write_xiu_answer`: a Xiu tool's answer to the streams, as JSON under `--json` and as lines without it.

use cli_host_replies::write_tool_form_result;
use ::server_core::protocol::{ToolContent, ToolResult};
use ::tool_support::folder::PARTIAL_INDEX_SIGN;
use serde_json::Value;
use std::io::Write;

/// A tool error, or text starting with `✗`, goes through `write_tool_form_result` as it is (to `err`, exit 1).
/// Otherwise the text (the content items before a last item that is exactly `PARTIAL_INDEX_SIGN`, joined) is
/// shown: under `json` as it is; without it, rendered by `render` when it parses as JSON, else as it is (a tool's
/// plain-words answer). A newline ends the shown text when it has none. The shown text and the sign, if any, then
/// go through `write_tool_form_result`, which places the sign as the other tool forms do. Every answer exits 0,
/// a not-found miss included: it is an answer, not an error.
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
    write_tool_form_result(&ToolResult { content, is_error: false }, json, out, err)
}
