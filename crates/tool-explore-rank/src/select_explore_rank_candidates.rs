use crate::ExploreFileGroup;

pub(crate) fn select_explore_rank_candidates(
    all: &[ExploreFileGroup],
    match_query: &str,
) -> (Vec<ExploreFileGroup>, usize, f64, usize) {
    let mentions_tests = match_query
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .any(|s| matches!(s, "test" | "tests" | "testing" | "spec" | "verify" | "verifies"));
    let non_low = all.iter().filter(|f| !f.meta.low_value || f.meta.pinned).cloned().collect::<Vec<_>>();
    let candidates = if !mentions_tests && non_low.len() >= 2 { non_low } else { all.to_vec() };
    let past_low_value = candidates.len();
    let top = candidates.iter().map(|f| f.meta.score).fold(0.0, f64::max);
    let floor = (top * 0.2).min(10.0).max(1.0);
    let mut relevant =
        candidates.iter().filter(|f| f.meta.score >= floor || f.meta.pinned).cloned().collect::<Vec<_>>();
    if relevant.len() < 3 {
        let min = if relevant.is_empty() { f64::EPSILON } else { 1.0 };
        relevant = candidates.into_iter().filter(|f| f.meta.score >= min || f.meta.pinned).collect();
        relevant.sort_by(|a, b| {
            b.meta
                .pinned
                .cmp(&a.meta.pinned)
                .then(b.meta.score.total_cmp(&a.meta.score))
                .then(b.nodes.len().cmp(&a.nodes.len()))
        });
        relevant.truncate(3);
    }
    let past_floor = relevant.len();
    (relevant, past_low_value, floor, past_floor)
}
