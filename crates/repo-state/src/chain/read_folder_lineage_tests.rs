use std::path::{Path, PathBuf};

use super::{read_folder_lineage, FolderLineage};
use crate::{ChangedPath, Layer, Lineage, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

pub(super) enum FolderVcs {
    Read(Result<Lineage, VcsError>),
    NoWatch,
    Head,
    Lineage,
    WatchError,
}

impl Vcs for FolderVcs {
    fn lineage(&self, dir: &Path) -> Result<Lineage, VcsError> {
        assert_eq!(dir, Path::new("repo"));
        let Self::Read(answer) = self else { unreachable!() };
        answer.clone()
    }
    fn head_watch_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        match self {
            Self::Head => Ok(vec![dir.join("HEAD")]),
            Self::WatchError => Err(VcsError::Unavailable),
            _ => unreachable!(),
        }
    }
    fn lineage_watch_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        match self {
            Self::Lineage => Ok(vec![dir.join("HEAD"), dir.join("main")]),
            Self::WatchError => Err(VcsError::Failed("refs".into())),
            _ => unreachable!(),
        }
    }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        unreachable!()
    }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        unreachable!()
    }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        unreachable!()
    }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        unreachable!()
    }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        unreachable!()
    }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        unreachable!()
    }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        unreachable!()
    }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        unreachable!()
    }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        unreachable!()
    }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> {
        unreachable!()
    }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        unreachable!()
    }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        unreachable!()
    }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        unreachable!()
    }
}

#[test]
fn read_folder_lineage_distinguishes_unborn_from_flat_and_other_errors() {
    let layers = vec![Layer {
        branch: Some("main".into()),
        commit: Revision("m1".into()),
        base: None,
        changes: vec![],
    }];
    let failed = VcsError::Failed("no commit found".into());
    for (case, answer, expected) in [
        ("flat", Ok(Lineage::Flat), Ok(FolderLineage::Flat)),
        ("unborn", Err(VcsError::Failed("no commit".into())), Ok(FolderLineage::Unborn)),
        ("layers", Ok(Lineage::Layers(layers.clone())), Ok(FolderLineage::Layers(layers))),
        ("not exact", Err(failed.clone()), Err(failed)),
        ("unavailable", Err(VcsError::Unavailable), Err(VcsError::Unavailable)),
    ] {
        assert_eq!(read_folder_lineage(&FolderVcs::Read(answer), Path::new("repo")), expected, "{case}");
    }
}
