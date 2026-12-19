// codechi:test zut
use std::collections::BTreeSet;
use std::path::Path;

use super::base_changed_paths::base_changed_paths;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::{ChangeKind, ChangedPath, Revision};

#[test]
fn only_a_different_recorded_base_needs_a_diff() {
    for (recorded, expected) in [
        (None, BTreeSet::new()),
        (Some(""), BTreeSet::new()),
        (Some("b2"), BTreeSet::new()),
        (Some("b1"), BTreeSet::from(["edited.rs".into(), "gone.rs".into()])),
    ] {
        let vcs = FakeVcs {
            changed_between: Box::new(|folder, from, to| {
                assert_eq!(folder, Path::new("/layer"));
                assert_eq!((from.0.as_str(), to.0.as_str()), ("b1", "b2"));
                Ok(vec![
                    ChangedPath { path: "edited.rs".into(), kind: ChangeKind::Changed },
                    ChangedPath { path: "gone.rs".into(), kind: ChangeKind::Deleted },
                ])
            }),
            ..FakeVcs::default()
        };
        let paths = base_changed_paths(&vcs, Path::new("/layer"), recorded, &Revision("b2".into())).unwrap();
        assert_eq!(paths, expected, "{recorded:?}");
        assert_eq!(vcs.calls.borrow().len(), usize::from(recorded == Some("b1")), "{recorded:?}");
    }
}
