//! `edge_flags`: the flags of one candidate row, in fork order.

use super::{missing_import, CandidateRow, FactsCache, SuspectFlag};
use tool_support::queries_shared::SUSPECT_CONFIDENCE_CUTOFF;

/// std-collision, missing-import, several-definitions (`definitions` is the target's count, > 1) and
/// low-confidence (strictly below the shared `SUSPECT_CONFIDENCE_CUTOFF`, the same cutoff the edge marks use), each
/// when it holds.
pub(crate) fn edge_flags(row: &CandidateRow, definitions: usize, cache: &mut FactsCache) -> Vec<SuspectFlag> {
    let mut flags = Vec::new();
    if cache.facts.is_std_method(&row.target_language, &row.target_name) {
        flags.push(SuspectFlag::StdCollision);
    }
    if missing_import(row, cache) {
        flags.push(SuspectFlag::MissingImport);
    }
    if definitions > 1 {
        flags.push(SuspectFlag::SeveralDefinitions);
    }
    if row.confidence < SUSPECT_CONFIDENCE_CUTOFF {
        flags.push(SuspectFlag::LowConfidence);
    }
    flags
}
