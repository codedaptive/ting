//! `write_suspects_result`: `handle_suspects`'s answer to the streams and the exit code (fork
//! resolution/extension.ts `registerSuspectsCommand`'s writes).

use ::cli_support::write_partial_index_sign;
use ::server_core::protocol::ToolResult;
use ::tool_support::folder::PARTIAL_INDEX_SIGN;
use std::io::Write;

/// A last content item that is exactly `PARTIAL_INDEX_SIGN` (`append_partial_index_sign`'s) is the sign; the other
/// items' texts are joined. Each line gets a newline added, since the handler's text ends without one. A tool error
/// (a failed store read) goes to `err` after `✗ suspects failed: `,
/// exit 1; text starting with `✗` (a refused argument) goes to `err`, exit 1; neither carries the sign. The report
/// goes to `out`, then the sign when there was one (`write_partial_index_sign`, placed by the command's JSON mode
/// `json`), exit 0. A failed write is not reported: the exit code says how the command went.
pub fn write_suspects_result(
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
    if result.is_error {
        let _ = writeln!(err, "✗ suspects failed: {text}");
        return 1;
    }
    if text.starts_with('✗') {
        let _ = writeln!(err, "{text}");
        return 1;
    }
    let answer = format!("{text}\n");
    let _ = out.write_all(answer.as_bytes());
    if signed {
        let _ = write_partial_index_sign(&answer, json, out, err);
    }
    0
}
