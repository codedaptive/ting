// codechi:test zit
use std::path::{Path, PathBuf};

use super::index_test_support::store_in;
use super::run_frameworks;
use crate::FRAMEWORKS_AT_INDEX_KEY;
use ::repo_state::git::{ChangedPath, Revision, SiblingWorkingCopy, VcsError, WorkingCopyFiles};
use ::shared::git::Vcs;
use ::store::StoreError;

pub(super) enum Top {
    Unread,
    Plain,
}

impl Vcs for Top {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Err(match self {
            Self::Unread => VcsError::Failed("denied".into()),
            Self::Plain => VcsError::NotAWorkingCopy,
        })
    }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { Err(VcsError::Unavailable) }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { Err(VcsError::Unavailable) }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { Err(VcsError::Unavailable) }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { Err(VcsError::Unavailable) }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Unavailable) }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { Err(VcsError::Unavailable) }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { Err(VcsError::Unavailable) }
}

#[test]
fn zit_run_frameworks_uses_the_recorded_set_only_when_the_top_is_unread() {
    let react = Some(r#"["react"]"#);
    for (row, vcs, metadata, detected, expected) in [
        ("unread-recorded", Top::Unread, react, true, Some(("react", true))),
        ("unread-missing", Top::Unread, None, true, None),
        ("plain-folder", Top::Plain, react, true, Some(("vue", false))),
        ("detection-unread-recorded", Top::Plain, react, false, Some(("react", true))),
        ("detection-unread-missing", Top::Plain, None, false, None),
    ] {
        let (root, store) = store_in(row);
        if let Some(value) = metadata {
            store.set_metadata(FRAMEWORKS_AT_INDEX_KEY, value, 1).unwrap();
        }
        let answer = run_frameworks(
            &vcs,
            &store,
            &root,
            false,
            &["app.js".to_string()],
            |_| detected.then(|| vec!["vue".to_string()]),
            std::convert::identity,
        );
        match (answer, expected) {
            (Ok((names, recorded)), Some((name, fallback))) => {
                assert_eq!(names, [name], "{row}");
                assert_eq!(recorded, fallback, "{row}");
            }
            (Err(StoreError::Unreadable { .. }), None) => {}
            (answer, expected) => panic!("{row}: {answer:?}, expected {expected:?}"),
        }
    }
}
