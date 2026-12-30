// codechi:test zut
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use super::{with_head_left_out_view, SparseNotRead};
use crate::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::shared::FileSourceError::NotFound;

#[test]
fn named_paths_read_head_and_unnamed_paths_stay_on_disk() {
    let root = Path::new("/unmaterialized-layer");
    let vcs = Head { top: Some(root.to_owned()), ..Default::default() };
    let paths = ["outside/edit.rs".into(), "outside/gone.rs".into()];
    with_head_left_out_view(&vcs, root, &paths, |files| {
        for (path, size, content) in [
            ("outside/edit.rs", Ok(4), Ok(Some(b"head".to_vec()))),
            ("outside/gone.rs", Err(NotFound), Err(NotFound)),
            ("unnamed.rs", Err(NotFound), Err(NotFound)),
        ] {
            let full = root.join(path);
            assert_eq!(files.metadata(&full).map(|m| m.size), size, "{path}");
            assert_eq!(files.symlink_metadata(&full).map(|m| m.size), size, "{path}");
            assert_eq!(files.read_file(&full, 4).map(|r| r.bytes), content, "{path}");
        }
    })
    .unwrap();
    assert_eq!(*vcs.files.lock().unwrap(), ["outside/edit.rs", "outside/gone.rs"]);
}

#[test]
fn failed_top_blocks_only_views_that_need_head() {
    let root = Path::new("/failed-top");
    let vcs = Head::default();
    for (paths, expected) in [(vec![], Ok(())), (vec!["outside/edit.rs".into()], Err(SparseNotRead))] {
        let mut read = false;
        let result = with_head_left_out_view(&vcs, root, &paths, |_| read = true);
        assert_eq!(result, expected, "{paths:?}");
        assert_eq!(read, paths.is_empty(), "{paths:?}");
        assert!(vcs.files.lock().unwrap().is_empty(), "{paths:?}");
    }
}

#[derive(Default)]
pub(super) struct Head {
    top: Option<PathBuf>,
    files: Mutex<Vec<String>>,
}

impl Vcs for Head {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        self.top.clone().ok_or_else(|| VcsError::Failed("top failed".into()))
    }

    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        assert!(self.top.is_some());
        Ok(Revision("current".into()))
    }

    fn file_bytes_at_revision(&self, _: &Path, head: &Revision, path: &str) -> Result<Option<Vec<u8>>, VcsError> {
        assert_eq!(head.0, "current");
        self.files.lock().unwrap().push(path.into());
        Ok((path != "outside/gone.rs").then(|| b"head".to_vec()))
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

    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }
}
