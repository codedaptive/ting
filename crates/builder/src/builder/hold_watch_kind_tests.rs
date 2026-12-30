// codechi:test zit
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::builder_test_support::idle_shared;
use super::hold_watch_kind::hold_watch_kind;
use super::WatchKind::{Filesystem, Vcs as VcsKind};
use ::repo_state::{ChangedPath, Layer, Lineage, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::watcher::WatchProbe;

struct GateVcs(Result<Lineage, VcsError>);

impl Vcs for GateVcs {
    fn lineage(&self, dir: &Path) -> Result<Lineage, VcsError> {
        assert_eq!(dir, Path::new("repo"));
        self.0.clone()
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

mod integration {
    use super::*;

    #[test]
    fn hold_watch_kind_uses_lineage_and_names_an_unknown_gate_once() {
        let (shared, recorded) = idle_shared("watch-kind");
        let layers = Ok(Lineage::Layers(vec![Layer {
            branch: Some("main".into()),
            commit: Revision("one".into()),
            base: None,
            changes: vec![],
        }]));
        for (gate, answer, expected) in [
            ("auto", Ok(Lineage::Flat), Filesystem),
            ("auto", layers.clone(), VcsKind),
            ("auto", Err(VcsError::Failed("no commit".into())), VcsKind),
            ("filesystem", layers.clone(), Filesystem),
            ("vcs", Ok(Lineage::Flat), Filesystem),
            ("vcs", layers.clone(), VcsKind),
            ("vcs", Err(VcsError::Unavailable), Filesystem),
            ("sometimes", layers, VcsKind),
            ("sometimes", Ok(Lineage::Flat), Filesystem),
        ] {
            let probe = WatchProbe {
                env: Some(HashMap::from([("CCTING_WATCH".into(), gate.into())])),
                is_wsl: Some(false),
            };
            let (kind, _) = hold_watch_kind(&shared, Path::new("repo"), &probe, &GateVcs(answer));
            assert_eq!(kind, expected, "{gate}");
        }
        assert_eq!(recorded.logs.all().iter().filter(|line| line.contains("sometimes")).count(), 1);
    }
}
