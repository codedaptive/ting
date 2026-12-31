use super::{AnswerKind, ToolContent};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ToolResult {
    pub content: Vec<ToolContent>,
    #[serde(rename = "isError", default, skip_serializing_if = "is_false")]
    pub is_error: bool,
    #[serde(skip)]
    pub kind: AnswerKind,
}

fn is_false(value: &bool) -> bool {
    !*value
}
