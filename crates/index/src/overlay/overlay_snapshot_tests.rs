// codechi:test zut
#[cfg(unix)]
use std::os::unix::fs::symlink;
#[cfg(windows)]
use std::os::windows::fs::symlink_file as symlink;

use super::overlay_snapshot::overlay_snapshot;
use ::repo_state::fake_vcs::FakeVcs;
use ::repo_state::{temp_dir, ChangeKind, ChangedPath, Revision, RevisionEntryKind, TrackedEntry, WorkTreeState};

#[test]
fn overlay_snapshot_includes_links_to_diff_and_dirty_paths() {
    let dir = temp_dir("overlay-snapshot");
    for (target, link) in [("a.py", "link.py"), ("b.py", "c.py")] {
        std::fs::write(dir.join(target), "pass").unwrap();
        symlink(target, dir.join(link)).unwrap();
    }
    symlink("gone.py", dir.join("dangling.py")).unwrap();
    for (case, diff, dirty, changed, removed, listed) in [
        ("diff", "a.py", "", vec!["a.py", "link.py"], vec![], true),
        ("dirty", "", "b.py", vec!["b.py", "c.py"], vec![], true),
        ("clean", "", "", vec![], vec![], false),
        ("gone", "", "gone.py", vec!["dangling.py"], vec!["gone.py"], true),
        ("both", "a.py", "link.py", vec!["a.py", "link.py"], vec![], true),
    ] {
        let vcs = FakeVcs {
            revision: Box::new(|_| Ok(Revision("head".into()))),
            changed_between: Box::new(move |_, _, _| {
                Ok(diff.split_whitespace().map(|path| ChangedPath {
                    path: path.into(),
                    kind: ChangeKind::Changed,
                }).collect())
            }),
            dirty_paths: Box::new(move |_| Ok(dirty.split_whitespace().map(String::from).collect())),
            tracked_entries: Box::new(|_| {
                Ok(["link.py", "c.py", "dangling.py"].into_iter().map(|path| TrackedEntry {
                    path: path.into(),
                    kind: RevisionEntryKind::Link,
                    state: WorkTreeState::CheckedOut,
                }).collect())
            }),
            ..Default::default()
        };
        let holds = |path: &str| dir.join(path).symlink_metadata().is_ok();
        let (changes, _, _) = overlay_snapshot(&vcs, &dir, &Revision("base".into()), &holds).unwrap();
        assert_eq!(changes.changed, changed, "{case}");
        assert_eq!(changes.removed, removed, "{case}");
        assert_eq!(vcs.calls.borrow().iter().any(|(name, _)| *name == "tracked_entries"), listed, "{case}");
    }
}
