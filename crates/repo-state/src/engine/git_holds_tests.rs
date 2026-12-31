// codechi:test zut
use super::git_holds::git_holds;
use super::HeldVerdict::{Held, NotHeld, Unknown};
use crate::temp_dir;
use ::vcs::VcsError;

#[test]
fn held_in_git_respects_tracked_exclusions_and_asks_for_ancestor_folders() {
    let root = temp_dir("git-left-out");
    let held = git_holds(root.to_path_buf(), Ok(true), ["docs/deep/a.rs".into()].into(), |_, asked| {
        match asked {
            "docs/" | "docs/deep/" => Ok(true),
            "unavailable" | "" => Err(VcsError::Unavailable),
            _ => Ok(false),
        }
    });
    for (path, expected) in [
        ("", true),
        ("docs/deep/a.rs", false),
        ("docs", false),
        ("docs/deep", false),
        ("unavailable", false),
        ("top.rs", true),
    ] {
        assert_eq!(held(path) == Held, expected, "{path}");
    }
}

#[test]
fn git_holds_only_reads_patterns_for_sparse_folders() {
    for (sparse, pattern, expected) in [
        (Ok(false), None, Held),
        (Err(VcsError::Unavailable), None, Unknown),
        (Ok(true), Some(Err(VcsError::Unavailable)), Unknown),
        (Ok(true), Some(Ok(true)), NotHeld),
        (Ok(true), Some(Ok(false)), Held),
    ] {
        let verdict = git_holds(".".into(), sparse, Default::default(), |_, _| pattern.clone().unwrap());
        assert_eq!(verdict("file.rs/"), expected);
    }
}
