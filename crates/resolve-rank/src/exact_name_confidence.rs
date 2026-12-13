//! `exact_name_confidence`: how sure an exact-name match among several candidates is.

use crate::closest_copy::closest_copy;
use crate::compute_path_proximity::compute_path_proximity;
use crate::is_decisive_same_file_match::is_decisive_same_file_match;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::same_ranking_language;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// The confidence of `best`, picked for `r` among `candidates` (fork `name-matcher.ts:14752-14766`): 0.9 for a
/// decisive same-file match, 0.8 for the uniquely closest copy (weighed among the candidates whose language
/// `same_ranking_language` ranks with the reference's when there are any; never the caller itself), 0.7 for a near
/// directory and 0.4 otherwise.
pub fn exact_name_confidence(
    best: &Node,
    r: &UnresolvedRef,
    candidates: &[&Node],
    ctx: &dyn ResolutionContext,
) -> f64 {
    let ranked_with = |c: &&Node| same_ranking_language(c.language, r.language);
    let weighed: Vec<&Node> = if candidates.iter().any(ranked_with) {
        candidates.iter().copied().filter(ranked_with).collect()
    } else {
        candidates.to_vec()
    };
    if is_decisive_same_file_match(best, r, candidates, ctx) {
        0.9
    } else if best.id != r.from_node_id
        && closest_copy(r, &weighed).is_some_and(|c| c.id == best.id)
    {
        0.8
    } else if compute_path_proximity(&r.file_path, &best.file_path) >= 30 {
        0.7
    } else {
        0.4
    }
}
