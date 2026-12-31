//! One way an answer set fails a hand-checked correct answer.
use crate::answer_key::AnswerKey;

/// Why an answer set does not show a correct answer. `Display` is in correct_failure_display.rs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CorrectFailure {
    /// The set has no answer `answer`.
    NoAnswer { id: String, answer: AnswerKey },
    /// The answer holds no JSON.
    NotJson { id: String, answer: AnswerKey },
    /// The answer is JSON, but no object under the entry's key carries every pair: the symbol is missing, or the
    /// call resolved to another target.
    NoMatch { id: String, answer: AnswerKey },
}
