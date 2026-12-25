use super::SearchResult;

pub(super) fn keep_best_hits(results: &mut Vec<SearchResult>, kept: usize) {
    results.sort_by(|a, b| b.score.total_cmp(&a.score));
    results.truncate(kept);
}
