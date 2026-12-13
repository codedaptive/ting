//! `AnswerKey::new`.
use crate::answer_key::AnswerKey;

impl AnswerKey {
    pub fn new(tool: &str, query: &str) -> AnswerKey {
        AnswerKey {
            tool: tool.to_string(),
            query: query.to_string(),
        }
    }
}
