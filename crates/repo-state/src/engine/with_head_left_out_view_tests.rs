// codechi:test zut
use std::cell::RefCell;
use std::path::{Path, PathBuf};

use super::with_head_left_out_view;
use crate::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::shared::FileSourceError::NotFound;

#[test]
fn named_paths_read_head_and_unnamed_paths_stay_on_disk() {
    let vcs = Head(RefCell::default());
    let root = Path::new("/unmaterialized-layer");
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
    });
    assert_eq!(*vcs.0.borrow(), ["outside/edit.rs", "outside/gone.rs"]);
}

struct Head(RefCell<Vec<String>>);

impl Vcs for Head {
    fn working_copy_root(&self, root: &Path) -> Result<PathBuf, VcsError> {
        Ok(root.to_owned())
    }

    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Ok(Revision("current".into()))
    }

    fn file_bytes_at_revision(&self, _: &Path, head: &Revision, path: &str) -> Result<Option<Vec<u8>>, VcsError> {
        assert_eq!(head.0, "current");
        self.0.borrow_mut().push(path.into());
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

    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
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
