//! `Difference::key`: which answer a difference is about, whatever its kind.
use crate::answer_key::AnswerKey;
use crate::difference::Difference;

impl Difference {
    pub fn key(&self) -> &AnswerKey {
        match self {
            Difference::Differs { key, .. }
            | Difference::MissingLeft { key }
            | Difference::MissingRight { key } => key,
        }
    }
}
