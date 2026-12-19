use super::{AnswerKind, ToolContent, ToolResult};

impl ToolResult {
    pub fn text(text: impl Into<String>) -> ToolResult {
        ToolResult {
            content: vec![ToolContent {
                kind: "text".to_string(),
                text: text.into(),
            }],
            is_error: false,
            kind: AnswerKind::Answer,
        }
    }
}
