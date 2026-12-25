// codechi:test zut
use std::collections::BTreeSet;

use super::{classify_moved_paths, MovedPathClasses};

#[test]
fn classifies_only_moved_paths_including_tombstones() {
    for (before, after, expected) in [
        (false, true, MovedPathClasses { enter: BTreeSet::from(["a.rs".into()]), ..Default::default() }),
        (true, true, MovedPathClasses { stay: BTreeSet::from(["a.rs".into()]), ..Default::default() }),
        (true, false, MovedPathClasses { leave: BTreeSet::from(["a.rs".into()]), ..Default::default() }),
        (false, false, MovedPathClasses { inherited: BTreeSet::from(["a.rs".into()]), ..Default::default() }),
    ] {
        let mut held = BTreeSet::from(["unmoved.rs".into()]);
        if before {
            held.insert("a.rs".into());
        }
        let actual = classify_moved_paths(&BTreeSet::from(["a.rs".into()]), &held, &|_| after);
        assert_eq!(actual, expected, "before={before}, after={after}");
    }
}
