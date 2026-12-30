// codechi:test zut
use std::path::{Path, PathBuf};

use super::current_watch_paths::current_watch_paths;
use ::repo_state::{ChangedPath, Layer, Lineage, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

pub(super) struct WatchVcs(pub(super) Result<usize, VcsError>);

impl Vcs for WatchVcs {
    fn lineage(&self, dir: &Path) -> Result<Lineage, VcsError> {
        assert_eq!(dir, Path::new("repo"));
        self.0.clone().map(|count| Lineage::Layers(vec![Layer {
            branch: Some("main".into()),
            commit: Revision("one".into()),
            base: None,
            changes: vec![],
        }; count]))
    }

    fn head_watch_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        assert_eq!(dir, Path::new("repo"));
        Ok(vec!["repo/HEAD".into()])
    }

    fn lineage_watch_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        assert_eq!(dir, Path::new("repo"));
        Ok(vec!["repo/HEAD".into(), "repo/main".into()])
    }

    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { unreachable!() }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { unreachable!() }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { unreachable!() }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { unreachable!() }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { unreachable!() }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unreachable!() }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unreachable!() }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unreachable!() }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unreachable!() }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { unreachable!() }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { unreachable!() }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { unreachable!() }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { unreachable!() }
}

#[test]
fn current_watch_paths_reads_the_current_lineage() {
    for (case, lineage, expected) in [
        ("one layer", Ok(1), Ok(vec![PathBuf::from("repo/HEAD")])),
        ("two layers", Ok(2), Ok(vec![PathBuf::from("repo/HEAD"), PathBuf::from("repo/main")])),
        ("lineage error", Err(VcsError::Unavailable), Err(VcsError::Unavailable)),
    ] {
        assert_eq!(current_watch_paths(&WatchVcs(lineage), Path::new("repo")), expected, "{case}");
    }
}
