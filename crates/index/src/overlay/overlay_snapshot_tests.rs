// codechi:test zut
use std::path::Path;

use super::overlay_snapshot::overlay_snapshot;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::{ChangeKind, ChangedPath, Revision};

#[test]
fn overlay_snapshot_returns_the_changes_the_head_and_the_dirty_checkpoint() {
    let rows: [(&str, Vec<&str>, Vec<&str>, Vec<&str>, &str); 3] = [
        ("dirty", vec!["edit.rs", "new.rs"], vec!["a.rs", "edit.rs", "new.rs"], vec!["gone.rs"], r#"{"commit":"h2","paths":["edit.rs","new.rs"]}"#),
        ("sparse", vec![], vec!["a.rs", "elsewhere.rs"], vec!["gone.rs"], r#"{"commit":"h2","paths":[]}"#),
        ("clean", vec![], vec!["a.rs"], vec!["gone.rs"], r#"{"commit":"h2","paths":[]}"#),
    ];
    for (row, dirty, changed, removed, checkpoint) in rows {
        let dirty: Vec<String> = dirty.into_iter().map(String::from).collect();
        let vcs = FakeVcs {
            is_sparse: Box::new(move |_| Ok(row == "sparse")),
            working_copy_root: Box::new(|root| Ok(root.to_owned())),
            sparse_leaves_out: Box::new(|_, path| Ok(matches!(path, "elsewhere.rs" | "unchanged.rs"))),
            revision: Box::new(|_| Ok(Revision("h2".into()))),
            changed_between: Box::new(|_, from, to| {
                assert_eq!((from.0.as_str(), to.0.as_str()), ("b1", "h2"));
                Ok(vec![
                    ChangedPath { path: "a.rs".into(), kind: ChangeKind::Changed },
                    ChangedPath { path: "gone.rs".into(), kind: ChangeKind::Deleted },
                    ChangedPath { path: "elsewhere.rs".into(), kind: ChangeKind::Changed },
                ])
            }),
            dirty_paths: Box::new(move |_| Ok(dirty.clone())),
            tracked_entries: Box::new(|_| Ok(vec![])),
            ..FakeVcs::default()
        };
        let holds = |path: &str| !matches!(path, "gone.rs" | "elsewhere.rs");
        let (changes, head, recorded) = overlay_snapshot(&vcs, Path::new("/layer"), &Revision("b1".into()), &holds).unwrap();
        assert_eq!(changes.changed, changed, "{row}");
        assert_eq!(changes.removed, removed, "{row}");
        assert_eq!(head, Revision("h2".into()), "{row}");
        assert_eq!(recorded, checkpoint, "{row}");
    }
}
