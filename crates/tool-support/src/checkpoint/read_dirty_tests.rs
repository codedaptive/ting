// codechi:test zit
use super::read_dirty::read_dirty;
use super::Dirty;
use ::repo_state::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::ccvcslib::{PathContent, UncommittedPath};
use std::path::{Path, PathBuf};

struct FakeVcs {
    entries: Result<Vec<UncommittedPath>, VcsError>,
}

impl Vcs for FakeVcs {
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Ok(vec!["x.rs".into()])
    }
    fn changed_between(
        &self,
        _: &Path,
        _: &Revision,
        _: &Revision,
    ) -> Result<Vec<ChangedPath>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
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
        Ok(PathBuf::from("/elsewhere"))
    }
    fn uncommitted_paths(&self, _: &Path) -> Result<Vec<UncommittedPath>, VcsError> {
        self.entries.clone()
    }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }
}

macro_rules! dirty_cases {
    ($( $name:ident: $entries:expr => $expected:expr ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let vcs = FakeVcs { entries: $entries };
                assert_eq!(read_dirty(Path::new("/project"), &vcs), $expected);
            }
        )+
    };
}

dirty_cases! {
    // Input: b.rs\0bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\na.rs\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n
    zut_read_dirty_preserves_entry_order: Ok(vec![
        UncommittedPath { path: b"b.rs".to_vec(), content: PathContent::Id("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into()) },
        UncommittedPath { path: b"a.rs".to_vec(), content: PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()) },
    ]) => Dirty::Hash("b1ed209e37b43e5ab1bef5e8ddd04c444edd1d494f8310e2c637cc409b4a6c51".into()),
    // Input: \xff.rs\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n
    zut_read_dirty_preserves_non_utf8_path: Ok(vec![
        UncommittedPath { path: b"\xff.rs".to_vec(), content: PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()) },
    ]) => Dirty::Hash("7012faa7652be8c25c06da7dc3e243f8374d2c6a41167f9377529f02340ec5af".into()),
    zut_read_dirty_empty: Ok(vec![]) => Dirty::None,
    zut_read_dirty_unavailable: Err(VcsError::Unavailable) => Dirty::None,
}
