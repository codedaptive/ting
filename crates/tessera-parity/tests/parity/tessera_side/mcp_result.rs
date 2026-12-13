//! The stdout of `tessera botlink call`: one raw MCP result holding `text`, marked isError when `is_error`.
use serde_json::json;

pub fn mcp_result(text: &str, is_error: bool) -> String {
    let content = json!([{ "type": "text", "text": text }]);
    match is_error {
        true => json!({ "content": content, "isError": true }).to_string(),
        false => json!({ "content": content }).to_string(),
    }
}
