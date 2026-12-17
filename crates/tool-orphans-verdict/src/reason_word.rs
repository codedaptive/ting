//! `reason_word`: the contract word of one of extract's inline reasons (server spec rule 64).

use ::extract_inline_facts::InlineReason;

/// The word rule 64 gives `reason`: `defer`, `spawn`, `captures`, `multi-return` or `not-single-statement`.
pub fn reason_word(reason: InlineReason) -> &'static str {
    match reason {
        InlineReason::Defer => "defer",
        InlineReason::Spawn => "spawn",
        InlineReason::Captures => "captures",
        InlineReason::MultiReturn => "multi-return",
        InlineReason::NotSingleStatement => "not-single-statement",
    }
}
