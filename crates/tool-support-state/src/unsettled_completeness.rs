//! `unsettled_completeness`: the judgement of an answer whose every read saw the index change.

use store_types::STATE_READ_TRIES;

use tool_support_completeness::{reason_details, Completeness, ReasonKind};

/// The completeness of an answer that has no rows because every one of the `STATE_READ_TRIES` reads saw a write
/// land (`StateRead::Unsettled`; SPEC-ting-server rule 46): one `cut-short` reason, `cut short by the index
/// changing during all 3 reads`.
pub fn unsettled_completeness() -> Completeness {
    let mut judged = Completeness::default();
    judged.add(reason_details(
        ReasonKind::CutShort,
        0,
        &[&format!("the index changing during all {STATE_READ_TRIES} reads")],
    ));
    judged
}
