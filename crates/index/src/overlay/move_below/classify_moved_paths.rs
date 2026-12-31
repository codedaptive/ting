use std::collections::BTreeSet;

use super::MovedPathClasses;

pub(crate) fn classify_moved_paths(
    moved: &BTreeSet<String>,
    held_before: &BTreeSet<String>,
    holds_after: &dyn Fn(&str) -> bool,
) -> MovedPathClasses {
    let mut classes = MovedPathClasses::default();
    for path in moved {
        let class = match (held_before.contains(path), holds_after(path)) {
            (false, true) => &mut classes.enter,
            (true, true) => &mut classes.stay,
            (true, false) => &mut classes.leave,
            (false, false) => &mut classes.inherited,
        };
        class.insert(path.clone());
    }
    classes
}
