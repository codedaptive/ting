//! The text of one MCP tool result, as `botlink call` prints it.
use serde_json::Value;

/// `content[0].text` and `isError` (false when absent) of `{"content":[{"type":"text","text":"..."}],
/// "isError"?: bool}`. Stdout that is not such an object is an error quoting it.
pub fn mcp_result_text(stdout: &str) -> Result<(String, bool), String> {
    let result: Value = serde_json::from_str(stdout).map_err(|e| format!("not an MCP result ({e}): {stdout}"))?;
    let text = result["content"][0]["text"]
        .as_str()
        .ok_or_else(|| format!("no content[0].text: {stdout}"))?;
    Ok((text.to_string(), result["isError"].as_bool().unwrap_or(false)))
}
