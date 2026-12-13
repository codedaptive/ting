//! `refusal_words`: why the builder refused a path, in plain words.

use ::tool_protocol::RefusalReason;

/// The plain sentence `changed` answers for a refused path's reason (server spec rule 38).
pub fn refusal_words(reason: RefusalReason) -> &'static str {
    match reason {
        RefusalReason::OutsideRoot => "This path is outside the project's folder.",
        RefusalReason::NotIndexable => "Ting does not index this kind of file.",
        RefusalReason::Ignored => "The project's ignore rules leave this path out of the index.",
    }
}
