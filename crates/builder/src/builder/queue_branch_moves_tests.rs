// codechi:test zit
use std::path::{Path, PathBuf};

use super::builder_test_support::idle_shared;
use super::queue_branch_moves::queue_branch_moves;
use crate::JobKind;
use ::repo_state::{ChangedPath, IgnoreRuleFile, Layer, Lineage, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::store::registry::{BranchTip, PreparingGraph, Publication, PublishOutcome, StoreState};

struct BranchVcs {
    levels: usize,
    scope_error: Option<&'static str>,
}

impl Vcs for BranchVcs {
    fn lineage(&self, _: &Path) -> Result<Lineage, VcsError> {
        Ok(Lineage::Layers(vec![Layer {
            branch: Some("main".into()),
            commit: Revision("new".into()),
            base: None,
            changes: vec![],
        }; self.levels]))
    }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { Ok("/repo/.git".into()) }
    fn ref_value(&self, _: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        Ok((name == "refs/heads/main").then(|| Revision("new".into())))
    }
    fn file_bytes_at_revision(&self, _: &Path, _: &Revision, _: &str) -> Result<Option<Vec<u8>>, VcsError> {
        match self.scope_error {
            Some(error) => Err(VcsError::Failed(error.into())),
            None => Ok(None),
        }
    }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { Err(VcsError::Unavailable) }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { Err(VcsError::Unavailable) }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { Err(VcsError::Unavailable) }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { Err(VcsError::Unavailable) }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Ok(vec![]) }
    fn ignore_rule_files_by_role(&self, _: &Path) -> Result<Vec<IgnoreRuleFile>, VcsError> { Ok(vec![]) }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { Err(VcsError::Unavailable) }
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> { Ok(dir.to_path_buf()) }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { Err(VcsError::Unavailable) }
}

mod integration {
    use super::*;

    macro_rules! rows {
        ($($name:ident: $levels:expr, $error:expr => $waiting:expr),* $(,)?) => {$ (
            mod $name {
                use super::*;

                #[test]
                fn queue_branch_moves_respects_lineage_ceiling() {
                    let (shared, recorded) = idle_shared(stringify!($name));
                    let graph = PreparingGraph {
                        repository: "/repo/.git".into(), branch: "main".into(), commit: "old".into(),
                        parent: None, scope_digest: "scope".into(),
                    };
                    let (graph_id, _) = shared.registry().prepare_graph(&graph).unwrap();
                    shared.registry().set_graph_state(graph_id, StoreState::Publishing, Some("old-graph")).unwrap();
                    let tips = vec![BranchTip { branch: "main".into(), commit: "old".into() }];
                    assert_eq!(shared.registry().publish(&Publication::Graph { graph_id, branch_tips: tips }).unwrap(), PublishOutcome::Published);
                    let vcs = BranchVcs { levels: $levels, scope_error: $error };
                    queue_branch_moves(&shared, Path::new("/repo"), &vcs);
                    let waiting = shared.lock().queue.state().waiting;
                    assert_eq!(waiting.len(), $waiting, "{waiting:?}");
                    if let Some(error) = vcs.scope_error {
                        assert!(recorded.logs.all().iter().any(|line| line.contains(error)));
                    }
                    if $waiting == 1 {
                        assert!(matches!(waiting[0].kind, JobKind::PrepareGraph | JobKind::BuildRootGraph));
                        assert_eq!(waiting[0].graph.as_ref().unwrap().commit, "new");
                    }
                }
            }
        )*};
    }

    rows!(
        within_ceiling: 8, None => 1,
        over_ceiling: 9, None => 0,
        unread_scope: 8, Some("scope-read-error") => 0,
    );
}
