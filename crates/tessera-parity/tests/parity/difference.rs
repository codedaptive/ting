//! One way two answer sets disagree.
use crate::answer_key::AnswerKey;

/// A difference between a left answer set (the reference, the fork's goldens) and a right one (the candidate).
/// `key()` is in difference_key.rs; `Display`, the comparer's report line, in difference_display.rs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Difference {
    /// Both sets answer `key` and the texts differ. `line` is the 1-based first line that differs; a side whose
    /// text ends before it shows an empty line.
    Differs {
        key: AnswerKey,
        line: usize,
        left: String,
        right: String,
    },
    /// Only the right set answers `key`.
    MissingLeft { key: AnswerKey },
    /// Only the left set answers `key`.
    MissingRight { key: AnswerKey },
}
