use std::collections::BTreeSet;

use super::union_paths::union_paths;

pub(super) fn held_or_recorded(
    recorded: Vec<String>,
    held: &BTreeSet<String>,
    on_disk: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    union_paths(recorded, held.iter().filter(|p| on_disk(p)).cloned().collect())
}
