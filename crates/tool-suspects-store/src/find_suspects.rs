//! `find_suspects`: the suspect call edges of one index, ranked (fork `findSuspectsInDb`).

use super::{candidate_rows, rank_suspects, StoreFacts, Suspect, SuspectOptions};
use resolve_base_model::context::ResolutionContext;
use graph_data::GraphError;

/// The candidate rows ranked over the store's and the project's facts. A read error from the rows, or the first one
/// a fact read met during the ranking, is the answer instead of the suspects.
pub fn find_suspects(
    reads: &dyn graph_api::NodeEdges,
    context: &dyn ResolutionContext,
    options: &SuspectOptions,
) -> Result<Vec<Suspect>, GraphError> {
    let facts = StoreFacts::new(reads, context);
    let suspects = rank_suspects(candidate_rows(reads)?, &facts, options);
    facts.take_error().map_or(Ok(suspects), Err)
}
