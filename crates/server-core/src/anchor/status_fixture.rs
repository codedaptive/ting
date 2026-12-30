use ::repo_state::{ChangedPath, Layer, Lineage, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::store::registry::{GenerationRecord, GraphRecord, OwnLayerKey, OwnLayerRecord, RegistryState, StoreState};
use std::path::{Path, PathBuf};

pub(super) fn state() -> RegistryState {
    let generation = |generation, state, pins| GenerationRecord {
        generation, state, pins, file: PathBuf::new(), search_index_file: PathBuf::new(),
    };
    let graph = |graph_id, identity: &str, branch: &str, parent: Option<&str>, digest: &str| GraphRecord {
        search_generation: 0,
        superseded_search_index_files: Vec::new(),
        graph_id, identity: Some(identity.into()), repository: "common".into(), commit: "commit".into(),
        branches: vec![branch.into()], parent: parent.map(String::from), scope_digest: digest.into(),
        file: Default::default(), search_index_file: Default::default(), state: StoreState::Published,
        last_used_at: None, unreferenced_since: None,
    };
    RegistryState {
        graphs: vec![
            graph(9, "unpinned", "main", None, "other"),
            graph(5, "middle", "work", Some("base"), "two"),
            graph(3, "base", "main", None, "one"),
        ],
        branches: vec![], jobs: vec![], rebuilt_at: None, leases: vec![],
        own_layers: vec![OwnLayerRecord {
            key: OwnLayerKey { folder: "repo".into(), index_folder: ".data".into() },
            current_generation: Some(7),
            generations: vec![
                generation(8, StoreState::Publishing, vec![]),
                generation(7, StoreState::Published, vec!["base".into(), "middle".into()]),
            ],
            last_used_at: None, unreferenced_since: None,
        }],
    }
}

pub(super) fn layer(name: &str) -> Layer {
    Layer { branch: Some(name.into()), commit: Revision("head".into()), base: None, changes: vec![] }
}

pub(super) struct StatusVcs(pub(super) Result<Lineage, VcsError>);

impl Vcs for StatusVcs {
    fn lineage(&self, _: &Path) -> Result<Lineage, VcsError> { self.0.clone() }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { Ok("required-common".into()) }
    fn merge_base(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Option<Revision>, VcsError> {
        Ok(Some(Revision("fork".into())))
    }
    fn file_bytes_at_revision(&self, _: &Path, _: &Revision, _: &str) -> Result<Option<Vec<u8>>, VcsError> {
        Ok(None)
    }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { unreachable!() }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        unreachable!()
    }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { unreachable!() }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { unreachable!() }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { unreachable!() }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unreachable!() }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unreachable!() }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unreachable!() }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { unreachable!() }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { unreachable!() }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { unreachable!() }
}
