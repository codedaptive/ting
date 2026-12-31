use ::server_core::protocol::{ToolContent, ToolResult};

use super::PARTIAL_INDEX_SIGN;

pub fn place_partial_index_sign(mut result: ToolResult, partial: bool) -> ToolResult {
    if !partial || result.is_error {
        return result;
    }
    let start = result
        .content
        .first()
        .filter(|item| item.kind == "text")
        .and_then(|item| crate::completeness::index_block_start(&item.text));
    match start {
        Some(start) => {
            let item = &mut result.content[0];
            let (before, block) = item.text.split_at(start);
            let sep = if before.is_empty() || before.ends_with("\n\n") {
                ""
            } else {
                "\n"
            };
            item.text = format!("{before}{sep}{PARTIAL_INDEX_SIGN}\n\n{block}");
        }
        None => result.content.push(ToolContent {
            kind: "text".to_string(),
            text: PARTIAL_INDEX_SIGN.to_string(),
        }),
    }
    result
}
