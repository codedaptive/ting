use std::collections::BTreeMap;

use super::extension_key::extension_key;

pub(in crate::database) fn tally_path_extensions<'a>(
    paths: impl IntoIterator<Item = &'a str>,
) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for key in paths.into_iter().filter_map(extension_key) {
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}
