//! `write_tool_form_result`: the result writer the tool forms share, a tool's answer to the streams and the exit
//! code (`<program> blast` and `<program> orphans`; fork blast/extension.ts:59-63 and orphans/extension.ts:61-65, the
//! same writes), and the last step of `write_xiu_answer` for every Xiu command.

use ::cli_support_requests::write_partial_index_sign;
use ::tool_protocol::ToolResult;
use ::tool_support_folder::PARTIAL_INDEX_SIGN;
use std::io::Write;

/// A last content item that is exactly `PARTIAL_INDEX_SIGN` (`append_partial_index_sign`'s) is the sign; the other
/// items' texts are joined with nothing between them. A tool error, or text starting with `✗` (a tool's
/// success-shaped refusals), goes to `err` with a newline added when it has none, exit 1, and carries no sign;
/// anything else is the report, written to `out` as it is, then the sign when there was one
/// (`write_partial_index_sign`, placed by the command's JSON mode `json`), exit 0. A failed write is not reported:
/// the exit code says how the command went.
pub fn write_tool_form_result(
    result: &ToolResult,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let (items, signed) = match result.content.split_last() {
        Some((last, rest)) if last.text == PARTIAL_INDEX_SIGN => (rest, true),
        _ => (result.content.as_slice(), false),
    };
    let text: String = items.iter().map(|content| content.text.as_str()).collect();
    if result.is_error || text.starts_with('✗') {
        let newline = if text.ends_with('\n') { "" } else { "\n" };
        let _ = write!(err, "{text}{newline}");
        return 1;
    }
    let _ = out.write_all(text.as_bytes());
    if signed {
        let _ = write_partial_index_sign(&text, json, out, err);
    }
    0
}
