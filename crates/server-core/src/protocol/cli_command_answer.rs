use super::AnswerKind;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliCommandAnswer {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    #[serde(skip)]
    pub kind: AnswerKind,
}
