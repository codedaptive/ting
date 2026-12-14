//! `find_suspects`: the suspect call edges of one index, ranked (fork `findSuspectsInDb`).

use super::{candidate_rows, rank_suspects, StoreFacts, Suspect, SuspectOptions};
use resolve_base_model::context::ResolutionContext;
use store::{EdgeReads, NodeReads, StoreError};

/// The candidate rows ranked over the store's and the project's facts. A read error from the rows, or the first one
/// a fact read met during the ranking, is the answer instead of the suspects.
pub fn find_suspects<R: NodeReads + EdgeReads>(
    reads: &R,
    context: &dyn ResolutionContext,
    options: &SuspectOptions,
) -> Result<Vec<Suspect>, StoreError> {
    let facts = StoreFacts::new(reads, context);
    let suspects = rank_suspects(candidate_rows(reads)?, &facts, options);
    facts.take_error().map_or(Ok(suspects), Err)
}
