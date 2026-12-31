use super::built_memo::BuiltMemo;
use super::first_build_root::first_build_root;
use super::first_call_own_layer::first_call_own_layer;
use super::published_own_layer::published_own_layer;
use super::unfinished_index_root::unfinished_index_root;
use crate::builder::ProjectEnsureOutcome;
use crate::engine::Engine;
use ::server_core::anchor::levels_in_layered_checkout;
use ::server_core::projects::folder_key;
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
        Self::pick_with_builder(engine, start, exact, folder, true)
    }

    pub(super) fn pick_for_sync(engine: &Engine, start: &Path, folder: Option<&str>) -> Self {
        Self::pick_with_builder(engine, start, true, folder, false)
    }

    fn pick_with_builder(
        engine: &Engine,
        start: &Path,
        exact: bool,
        folder: Option<&str>,
        first_call: bool,
    ) -> Self {
        if let Some(levels) = engine.lineage_over(start) {
            return Self::OverCeiling(start.to_path_buf(), levels);
        }
        let levels = if exact { 1 } else { levels_in_layered_checkout(start) };
        Self::pick_with(
            engine,
            start,
            exact,
            levels,
            folder,
            true,
            first_call,
            &|dir| engine.projects.index_built_in(dir, folder),
            &|dir| engine.own_layer_built(dir, folder_key(dir, folder).as_deref()),
        )
    }

    pub(super) fn pick_without_builder(
        engine: &Engine,
        start: &Path,
        exact: bool,
        folder: Option<&str>,
        levels: usize,
        memo: &BuiltMemo,
    ) -> Self {
        for root in start.ancestors().take(levels) {
            if engine.projects.is_fenced_in(root, folder) {
                return Self::Ready(root.to_path_buf());
            }
            if memo.built(engine, root, folder) {
                break;
            }
        }
        Self::pick_with(
            engine,
            start,
            exact,
            levels,
            folder,
            false,
            false,
            &|dir| memo.built(engine, dir, folder),
            &|dir| memo.own_layer_built(engine, dir, folder),
        )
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
        let rebuild = if ensure {
            Store::needs_rebuild(&path)
        } else {
            Store::status_needs_rebuild(&path).unwrap_or(false)
        };
        let open = if ensure { Store::open_reader } else { Store::open_status_reader };
        let count0 = || matches!(open(&path).and_then(|store| store.write_count()), Ok(0));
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

    fn pick_with(
        engine: &Engine,
        start: &Path,
        exact: bool,
        levels: usize,
        folder: Option<&str>,
        ensure: bool,
        first_call: bool,
        built: &dyn Fn(&Path) -> bool,
        own_layer_built: &dyn Fn(&Path) -> Option<bool>,
    ) -> Self {
        if let Some(root) = first_build_root(start, levels, folder, built) {
            return Self::Building(root);
        }
        let disk = if exact {
            built(start).then(|| start.to_path_buf())
        } else {
            start.ancestors().take(levels).find(|dir| built(dir)).map(Path::to_path_buf)
        };
        if let Some(root) = disk {
            if own_layer_built(&root) == Some(true) {
                return Self::Ready(root);
            }
            return Self::disk_root(engine, root, folder, ensure);
        }
        let owed = if ensure { super::queue_owed_rebuild::queue_owed_rebuild(engine, start, exact, folder) } else { super::owed_rebuild_root::owed_rebuild_root(start, exact, folder) };
        if let Some(root) = owed { return Self::Building(root); }
        if engine.state_dir.is_none() || (ensure && engine.builder.is_none()) {
            return Self::Missing;
        }
        if let Some(root) = published_own_layer(engine, start, exact, own_layer_built) {
            return Self::Ready(root);
        }
        first_call_own_layer(engine, start, folder, ensure && first_call)
    }
}
