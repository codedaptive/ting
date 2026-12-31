use ::cli_support::write_signed_answer;
use ::server_core::protocol::ToolResult;
use ::tool_support::folder::PARTIAL_INDEX_SIGN;
use std::io::Write;

pub(crate) fn write_suspects_result(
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
    let _ = write_signed_answer(&format!("{text}\n"), signed, json, out, err);
    0
}
