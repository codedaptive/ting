// codechi:test zit
use std::path::{Path, PathBuf};

use super::list_worktrees_of_common_dir;
#[cfg(unix)]
use crate::git::fake_vcs::sibling;
use crate::git::fake_vcs::FakeVcs;
use crate::git::temp_dir;
#[cfg(unix)]
use crate::Revision;
use crate::{SiblingWorkingCopy, VcsError};

/// (case, shared_store's answer, the listing, expected result, how many of the two questions were asked)
type Row =
    (&'static str, Result<PathBuf, VcsError>, Result<Vec<SiblingWorkingCopy>, VcsError>, Option<Vec<PathBuf>>, usize);

/// Runs one row against `common_dir`: the result, then which of the two questions were asked, in order.
fn check_row(common_dir: &Path, (case, store, listing, expected, asked): Row) {
    let vcs = FakeVcs {
        shared_store: Box::new(move |_| store.clone()),
        sibling_working_copies: Box::new(move |_| listing.clone()),
        ..FakeVcs::default()
    };
    assert_eq!(list_worktrees_of_common_dir(&vcs, common_dir), expected, "{case}");
    let calls = [("shared_store", common_dir.to_path_buf()), ("sibling_working_copies", common_dir.to_path_buf())];
    assert_eq!(*vcs.calls.borrow(), calls[..asked].to_vec(), "{case}");
}

#[test]
fn lists_only_when_the_common_dir_is_its_own_store() {
    let dir = temp_dir("worktrees-of-common-dir");
    std::fs::create_dir_all(dir.join("repo/.git")).unwrap();
    std::fs::create_dir_all(dir.join("outer/.git")).unwrap();
    let common_dir = dir.join("repo/.git");
    let rows: [Row; 3] = [
        ("store answers another repository", Ok(dir.join("outer/.git")), Ok(vec![]), None, 1),
        ("store question fails", Err(VcsError::NotAWorkingCopy), Ok(vec![]), None, 1),
        ("listing fails", Ok(dir.join("repo/.git")), Err(VcsError::Failed("denied".into())), None, 2),
    ];
    for row in rows {
        check_row(&common_dir, row);
    }
}

#[cfg(unix)]
#[test]
fn lists_when_the_store_answers_itself_spelled_through_a_link() {
    let dir = temp_dir("worktrees-of-common-dir-link");
    std::fs::create_dir_all(dir.join("repo/.git")).unwrap();
    std::os::unix::fs::symlink(dir.join("repo/.git"), dir.join("store-link")).unwrap();
    let copies = vec![
        sibling(dir.join("store-link"), Some(Revision("1111aaaa".into()))),
        sibling(dir.join("repo/../pruned"), None),
    ];
    check_row(
        &dir.join("repo/.git"),
        (
            "store answers itself, spelled through a link",
            Ok(dir.join("store-link")),
            Ok(copies),
            Some(vec![dir.join("store-link"), dir.join("repo/../pruned")]),
            2,
        ),
    );
}
