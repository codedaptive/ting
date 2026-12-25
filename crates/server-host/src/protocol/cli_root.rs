use super::first_build_root::first_build_root;
use super::first_call_own_layer::first_call_own_layer;
use super::unfinished_index_root::unfinished_index_root;
use crate::builder::ProjectEnsureOutcome;
use crate::engine::Engine;
use ::server_core::anchor::nearest_built_root;
use ::server_core::projects::folder_key;
use ::shared::git::canonical_path;
use ::store::Store;
use std::path::{Path, PathBuf};

pub(super) enum CliRoot {
    Ready(PathBuf),
    Building(PathBuf),
    OverCeiling(PathBuf, usize),
    Missing,
}

impl CliRoot {
    pub(super) fn pick(engine: &Engine, start: &Path, exact: bool, folder: Option<&str>) -> Self {
        if let Some(levels) = engine.lineage_over(start) {
            return Self::OverCeiling(start.to_path_buf(), levels);
        }
        Self::pick_with(engine, start, exact, folder, true)
    }

    pub(super) fn pick_without_builder(engine: &Engine, start: &Path, exact: bool, folder: Option<&str>) -> Self {
        if let Some(levels) = engine.lineage_over(start) {
            return Self::OverCeiling(start.to_path_buf(), levels);
        }
        for root in start.ancestors().take(if exact { 1 } else { usize::MAX }) {
            if engine.projects.is_fenced_in(root, folder) {
                return Self::Ready(root.to_path_buf());
            }
            if engine.projects.index_built_in(root, folder) {
                break;
            }
        }
        Self::pick_with(engine, start, exact, folder, false)
    }

    pub(super) fn disk_root(
        engine: &Engine,
        root: PathBuf,
        folder: Option<&str>,
        ensure: bool,
    ) -> Self {
        if ensure && engine.builder.is_none() {
            return Self::Ready(root);
        }
        let path = ::store::location::database_path_in(&root, folder);
        let rebuild = Store::needs_rebuild(&path);
        let count0 = || matches!(Store::open_reader(&path).and_then(|store| store.write_count()), Ok(0));
        let Some(builder) = engine.builder.as_deref().filter(|_| ensure) else {
            return if rebuild || count0() { Self::Building(root) } else { Self::Ready(root) };
        };
        let key = folder_key(&root, folder);
        let key = key.as_deref();
        if rebuild {
            return Self::rebuild_root(builder, root, key);
        }
        if count0() {
            return unfinished_index_root(builder, root, key);
        }
        Self::Ready(root)
    }

    fn rebuild_root(builder: &dyn crate::builder::ProjectBuilder, root: PathBuf, key: Option<&str>) -> Self {
        match builder.ensure_in(&root, &root, key) {
            ProjectEnsureOutcome::Building { root } => Self::Building(root),
            ProjectEnsureOutcome::OverCeiling { root, levels } => Self::OverCeiling(root, levels),
            _ => Self::Ready(root),
        }
    }

    fn pick_with(engine: &Engine, start: &Path, exact: bool, folder: Option<&str>, ensure: bool) -> Self {
        let built = |dir: &Path| engine.projects.index_built_in(dir, folder);
        if let Some(root) = first_build_root(start, exact, folder, &built) {
            return Self::Building(root);
        }
        let disk = if exact {
            built(start).then(|| start.to_path_buf())
        } else {
            nearest_built_root(start, &built)
        };
        if let Some(root) = disk {
            if own_layer_is_built(engine, &root, folder) {
                return Self::Ready(root);
            }
            return Self::disk_root(engine, root, folder, ensure);
        }
        if engine.state_dir.is_none() || (ensure && engine.builder.is_none()) {
            return Self::Missing;
        }
        if let Some(root) = published_own_layer(engine, start, exact, folder) {
            return Self::Ready(root);
        }
        first_call_own_layer(engine, start, folder, ensure)
    }
}

fn published_own_layer(engine: &Engine, start: &Path, exact: bool, folder: Option<&str>) -> Option<PathBuf> {
    let root = engine.vcs_root(start).filter(|root| !exact || canonical_path(root) == canonical_path(start))?;
    own_layer_is_built(engine, &root, folder).then_some(root)
}

fn own_layer_is_built(engine: &Engine, root: &Path, folder: Option<&str>) -> bool {
    engine.own_layer_built(root, folder_key(root, folder).as_deref()) == Some(true)
}
