//! An answer key as people read it, and as its file path below an answer-set folder reads: `tool/query`.
use std::fmt;

use crate::answer_key::AnswerKey;

impl fmt::Display for AnswerKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.tool, self.query)
    }
}
