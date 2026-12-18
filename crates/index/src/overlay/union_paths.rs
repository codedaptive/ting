use std::collections::BTreeSet;

pub(super) fn union_paths(recorded: Vec<String>, held: BTreeSet<String>) -> Vec<String> {
    let mut paths: BTreeSet<String> = held;
    paths.extend(recorded);
    paths.into_iter().collect()
}
