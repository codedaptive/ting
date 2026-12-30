// codechi:test zut
use std::path::{Path, PathBuf};

use crate::discover::list_git_ignored_directories;
use ccvcslib::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

struct ListsIgnoredEntries(Result<Vec<PathBuf>, VcsError>);

impl Vcs for ListsIgnoredEntries {
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.0.clone()
    }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }
}

#[test]
fn list_git_ignored_directories_asks_the_vcs_it_is_given() {
    let absent = Path::new("/tessera-ignored-dirs-absent");
    let listed = ListsIgnoredEntries(Ok(vec!["x".into(), "y/".into()]));
    let failed = ListsIgnoredEntries(Err(VcsError::Failed("ignored listing failed".into())));
    assert_eq!(list_git_ignored_directories(&listed, absent).unwrap(), ["x/", "y/"]);
    assert_eq!(list_git_ignored_directories(&failed, absent), None);
}

#[cfg(unix)]
#[test]
fn list_git_ignored_directories_marks_every_entry_exactly_once() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let vcs = ListsIgnoredEntries(Ok(vec![
        "same/".into(),
        "same".into(),
        OsStr::from_bytes(b"n\xff/").into(),
        OsStr::from_bytes(b"n\xff").into(),
    ]));
    assert_eq!(
        list_git_ignored_directories(&vcs, Path::new("/repo")).unwrap(),
        ["same/", "same/", "n\u{FFFD}/", "n\u{FFFD}/"]
    );
}
