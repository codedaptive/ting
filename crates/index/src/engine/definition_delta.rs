//! `definition_delta`: the names whose definition set a sync changed.

use std::collections::BTreeSet;

pub(crate) fn definition_delta(before: &BTreeSet<(String, String)>, after: &BTreeSet<(String, String)>) -> Vec<String> {
    let names: BTreeSet<&str> = before.symmetric_difference(after).map(|(_, name)| name.as_str()).collect();
    names.into_iter().map(str::to_string).collect()
}
