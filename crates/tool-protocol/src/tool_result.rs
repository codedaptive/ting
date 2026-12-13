//! A tool's answer to one call: the `result` of a `tools/call` reply.

use serde::{Deserialize, Serialize};

/// The `result` of a `tools/call`: `{"content": [...]}`, plus `"isError": true` only when set. Expected
/// conditions (a missing `projectPath`, a path outside the anchor) are answered without `isError`: an error
/// teaches the agent to abandon the tools for the session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolResult {
    pub content: Vec<ToolContent>,
    #[serde(rename = "isError", default, skip_serializing_if = "is_false")]
    pub is_error: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl ToolResult {
    /// An answer of one text item, not an error.
    pub fn text(text: impl Into<String>) -> ToolResult {
        ToolResult {
            content: vec![ToolContent {
                kind: "text".to_string(),
                text: text.into(),
            }],
            is_error: false,
        }
    }
}

/// One item of a tool answer's `content` array, `{"type": "text", "text": ...}` on the wire.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolContent {
    /// The MCP content type; the server's tools answer `text`.
    #[serde(rename = "type")]
    pub kind: String,
    pub text: String,
}
