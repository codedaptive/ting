// codechi:test zut
use std::path::{Path, PathBuf};

use super::lineage_over_ceiling;
use crate::{ChangedPath, Layer, Lineage, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

struct LineageVcs(Result<Lineage, VcsError>);

impl Vcs for LineageVcs {
    fn lineage(&self, _: &Path) -> Result<Lineage, VcsError> {
        self.0.clone()
    }

    fn merge_base(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Option<Revision>, VcsError> {
        unreachable!()
    }
    fn is_ancestor(&self, _: &Path, _: &Revision, _: &Revision) -> Result<bool, VcsError> {
        unreachable!()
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
fn lineage_over_ceiling_reports_only_known_excess_depth() {
    let layer = Layer { branch: None, commit: Revision("tip".into()), base: None, changes: vec![] };
    let layers = |count| Ok(Lineage::Layers(vec![layer.clone(); count]));
    for (case, answer, expected) in [
        ("flat", Ok(Lineage::Flat), None),
        ("unborn", Err(VcsError::Failed("no commit".into())), None),
        ("at ceiling", layers(8), None),
        ("over ceiling", layers(9), Some(9)),
        ("unknown", Err(VcsError::Unavailable), None),
    ] {
        assert_eq!(lineage_over_ceiling(&LineageVcs(answer), Path::new(".")), expected, "{case}");
    }
}
