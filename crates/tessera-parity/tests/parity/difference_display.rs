//! A difference as the comparer reports it: a kind word, the answer's `tool/query`, and for a differing answer
//! the line number and both lines quoted.
use std::fmt;

use crate::difference::Difference;

impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Difference::Differs {
                key,
                line,
                left,
                right,
            } => {
                write!(
                    f,
                    "DIFFERS {key} line {line}\n  left:  {left:?}\n  right: {right:?}"
                )
            }
            Difference::MissingLeft { key } => {
                write!(f, "MISSING-LEFT {key} (only the right set answers it)")
            }
            Difference::MissingRight { key } => {
                write!(f, "MISSING-RIGHT {key} (only the left set answers it)")
            }
        }
    }
}
