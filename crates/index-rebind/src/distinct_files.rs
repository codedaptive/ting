//! `distinct_files`: the distinct file paths of a sequence, in first-seen order.

use std::collections::HashSet;

/// The `Some` paths of `paths`, each once, in the order each first appears; `None` entries are skipped. Order is
/// kept, not sorted, so the result follows the references as they were written. `rebind_reopen` checks each returned
/// file for synthesis.
pub(super) fn distinct_files(paths: impl IntoIterator<Item = Option<String>>) -> Vec<String> {
    let mut seen = HashSet::new();
    paths.into_iter().flatten().filter(|file| seen.insert(file.clone())).collect()
}
