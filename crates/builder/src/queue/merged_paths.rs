use std::collections::BTreeSet;

pub(super) fn merged_paths(waiting: &[String], new: &[String]) -> Option<Vec<String>> {
    if waiting.is_empty() {
        return None;
    }
    if new.is_empty() {
        return Some(Vec::new());
    }
    let mut paths: BTreeSet<_> = waiting.iter().collect();
    let before = paths.len();
    paths.extend(new);
    (paths.len() > before).then(|| paths.into_iter().cloned().collect())
}
