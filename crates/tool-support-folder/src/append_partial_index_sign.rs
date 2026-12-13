//! `append_partial_index_sign`: the partial-index sign added to a partial folder's answer.

use ::server_core::protocol::{ToolContent, ToolResult};

use crate::PARTIAL_INDEX_SIGN;

/// `result` with `PARTIAL_INDEX_SIGN` as one more text item after its own when `partial` and `result` is not an
/// error; otherwise `result` unchanged. The sign is its own item, so an answer whose first item is JSON stays valid
/// JSON and the answer's own text is untouched.
pub fn append_partial_index_sign(mut result: ToolResult, partial: bool) -> ToolResult {
    if partial && !result.is_error {
        result.content.push(ToolContent { kind: "text".to_string(), text: PARTIAL_INDEX_SIGN.to_string() });
    }
    result
}
