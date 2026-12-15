//! `search_score`: the rescoring of each candidate in the fork's `searchNodes` (queries.ts:1886-1904).

use crate::kind_bonus;
use crate::name_match_bonus;
use crate::PathRelevanceQuery;
use crate::DEPRIORITIZED_NAME_BONUS_SCALE;
use ::shared_model::Node;

/// A candidate's final score: its source score (`|bm25|` for an FTS row, the fixed score of a LIKE, fuzzy or
/// filter-only row, the best score so far for an exact-name supplement) plus `kind_bonus`, the path relevance, and
/// the name-match bonus, the last rounded to `round(bonus × 0.75)` when the node's path is deprioritized.
///
/// `scoring_query` is the parsed text, or the raw query when the text is empty; `path_query` is
/// `PathRelevanceQuery::new(scoring_query, project_name_tokens)`, made once per search. The fork rescores only when
/// that query is non-empty; the caller then sorts by this score, descending and stable, and keeps the first `limit`.
pub fn search_score(
    base: f64,
    node: &Node,
    scoring_query: &str,
    path_query: &PathRelevanceQuery,
    deprioritized: bool,
) -> f64 {
    let name_bonus = f64::from(name_match_bonus(&node.name, scoring_query));
    let name_bonus = if deprioritized {
        // Math.round; the value is non-negative, where it and f64::round agree.
        (name_bonus * DEPRIORITIZED_NAME_BONUS_SCALE).round()
    } else {
        name_bonus
    };
    base + f64::from(kind_bonus(node.kind))
        + f64::from(path_query.score(&node.file_path, deprioritized))
        + name_bonus
}
