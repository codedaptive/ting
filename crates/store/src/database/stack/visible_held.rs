use std::collections::BTreeSet;

pub(super) fn visible_held(held_top_first: Vec<BTreeSet<String>>) -> Vec<BTreeSet<String>> {
    let mut above = BTreeSet::new();
    held_top_first
        .into_iter()
        .map(|held| held.into_iter().filter(|path| above.insert(path.clone())).collect())
        .collect()
}
