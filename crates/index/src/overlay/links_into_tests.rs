// codechi:test zut
#[cfg(unix)]
use std::os::unix::fs::symlink;
#[cfg(windows)]
use std::os::windows::fs::symlink_file as symlink;

use super::links_into::links_into;
use ::repo_state::fake_vcs::FakeVcs;
use ::repo_state::RevisionEntryKind::{File, Link};
use ::repo_state::{temp_dir, TrackedEntry, VcsError, WorkTreeState};

#[test]
fn links_into_selects_held_tracked_links_to_relative_targets() {
    let dir = temp_dir("links-into");
    std::fs::create_dir(dir.join("sub")).unwrap();
    symlink("a.py", dir.join("link.py")).unwrap();
    symlink(".././a.py", dir.join("sub/up.py")).unwrap();
    symlink("../a.py", dir.join("escape.py")).unwrap();
    symlink(dir.join("a.py"), dir.join("absolute.py")).unwrap();
    for (case, paths, kind, held, target, expected, listed) in [
        ("same", "link.py", Link, true, "a.py", vec!["link.py"], true),
        ("parent", "sub/up.py", Link, true, "a.py", vec!["sub/up.py"], true),
        ("other", "link.py", Link, true, "b.py", vec![], true),
        ("escape", "escape.py", Link, true, "a.py", vec![], true),
        ("absolute", "absolute.py", Link, true, "a.py", vec![], true),
        ("file", "link.py", File, true, "a.py", vec![], true),
        ("not held", "link.py", Link, false, "a.py", vec![], true),
        ("empty", "link.py", Link, true, "", vec![], false),
        ("unavailable", "", Link, true, "a.py", vec![], true),
        ("ordered", "sub/up.py link.py link.py", Link, true, "a.py", vec!["link.py", "sub/up.py"], true),
    ] {
        let vcs = FakeVcs {
            tracked_entries: Box::new(move |_| {
                if paths.is_empty() {
                    return Err(VcsError::Unavailable);
                }
                Ok(paths.split_whitespace().map(|path| TrackedEntry {
                    path: path.into(),
                    kind,
                    state: WorkTreeState::CheckedOut,
                }).collect())
            }),
            ..Default::default()
        };
        let actual = links_into(&vcs, &dir, &target.split_whitespace().collect(), &|_| held).unwrap();
        assert_eq!(actual, expected, "{case}");
        assert_eq!(vcs.calls.borrow().iter().any(|(name, _)| *name == "tracked_entries"), listed, "{case}");
    }
}
