//! `search_name_substring`: one search over distinct ASCII-folded names, then ordered matching entries.

use regex::Regex;
use store_connection::NameSubstringIndex;
use store_types::NameSubstringOptions;

/// None retains SQLite if its wildcard pattern cannot be represented by the regex engine.
/// Literal words use string search; `_` consumes one Unicode scalar, never the NUL name separator.
pub(crate) fn search_name_substring(
    index: &NameSubstringIndex,
    substring: &str,
    kinds: &[String],
    options: &NameSubstringOptions,
    kind_order: bool,
) -> Option<Vec<String>> {
    let needle = substring.to_ascii_lowercase();
    let wildcard = if needle.contains('_') {
        Some(Regex::new(&needle.split('_').map(regex::escape).collect::<Vec<_>>().join("[^\\x00]")).ok()?)
    } else {
        None
    };
    let next = |from| match &wildcard {
        Some(re) => re.find_at(&index.hay, from).map(|m| m.start()),
        None => index.hay.get(from..)?.find(&needle).map(|at| from + at),
    };
    let mut hits = Vec::new();
    let mut from = 0;
    while let Some(at) = next(from) {
        let group = index.starts.partition_point(|start| *start <= at).checked_sub(1)?;
        let start = index.starts[group];
        if !(options.exclude_prefix && next(start) == Some(start)) {
            hits.extend(index.groups[group].iter().copied().filter(|entry| kinds.contains(&index.entries[*entry].1)));
        }
        // Each folded name contributes all its entries once, even if the word occurs several times.
        from = index.starts[group + 1];
    }
    hits.sort_unstable_by_key(|entry| {
        let row = &index.entries[*entry];
        (row.2, if kind_order { *entry as i64 } else { row.3 })
    });
    if options.limit >= 0 {
        hits.truncate(usize::try_from(options.limit).unwrap_or(usize::MAX));
    }
    Some(hits.into_iter().map(|entry| index.entries[entry].0.clone()).collect())
}
