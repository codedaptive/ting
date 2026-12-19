use std::collections::BTreeMap;

use ::shared::Language;

use super::hidden_totals::HiddenTotals;
use super::remaining::remaining;

pub(super) fn merged_hidden_parsed(
    base: Vec<(Language, usize, usize)>,
    hidden: &HiddenTotals,
    overlay: Vec<(Language, usize, usize)>,
) -> Vec<(Language, usize, usize)> {
    let mut counts = BTreeMap::<Language, (usize, usize)>::new();
    for (language, files, parsed) in base.into_iter().chain(overlay) {
        let entry = counts.entry(language).or_default();
        entry.0 += files;
        entry.1 += parsed;
    }
    let mut result = Vec::new();
    for (language, (files, parsed)) in counts {
        let files = remaining(files, *hidden.parsed_files.get(&language).unwrap_or(&0));
        if files > 0 {
            let parsed = remaining(parsed, *hidden.parsed.get(&language).unwrap_or(&0));
            result.push((language, files, parsed));
        }
    }
    result.sort_by_key(|entry| entry.0.as_str());
    result
}
