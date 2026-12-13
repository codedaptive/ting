//! A test fixture: a MissingRight difference for one tool/query answer key, shared by the split_known tests in both groups.
use crate::answer_key::AnswerKey;
use crate::difference::Difference;

pub(crate) fn missing(tool: &str, query: &str) -> Difference {
    Difference::MissingRight {
        key: AnswerKey::new(tool, query),
    }
}
