use shared_text::locale_compare;
use std::collections::HashMap;

/// Port of grep-core.ts `rankPaths`: equal-comparing paths share a consecutive rank.
/// `locale_compare` orders non-ASCII differently from the fork's ICU collator.
pub(crate) fn rank_paths(paths: &[String]) -> HashMap<String, usize> {
    let mut sorted = paths.to_vec();
    sorted.sort_by(|a, b| locale_compare(a, b));
    let mut ranks = HashMap::new();
    let mut rank = 0;
    for (index, path) in sorted.iter().enumerate() {
        if index > 0 && !locale_compare(&sorted[index - 1], path).is_eq() {
            rank += 1;
        }
        ranks.insert(path.clone(), rank);
    }
    ranks
}
