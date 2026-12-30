//! A correct-answer failure as the checker reports it: a kind word, the entry's id and the answer it read.
use std::fmt;

use crate::correct_failure::CorrectFailure;

impl fmt::Display for CorrectFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CorrectFailure::NoAnswer { id, answer } => {
                write!(f, "NO-ANSWER {id}: the set has no {answer}")
            }
            CorrectFailure::NotJson { id, answer } => {
                write!(f, "NOT-JSON {id}: {answer} holds no JSON")
            }
            CorrectFailure::NoMatch { id, answer } => {
                write!(f, "WRONG {id}: {answer} does not show it")
            }
        }
    }
}
