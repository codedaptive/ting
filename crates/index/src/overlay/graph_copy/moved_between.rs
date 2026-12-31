use std::collections::{BTreeMap, BTreeSet};

pub(super) fn moved_between(then: &BTreeMap<String, String>, now: &BTreeMap<String, String>) -> BTreeSet<String> {
    then.keys()
        .chain(now.keys())
        .filter(|path| then.get(*path) != now.get(*path))
        .cloned()
        .collect()
}
