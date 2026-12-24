use super::first_build_root::first_build_root;
use super::first_call_own_layer::first_call_own_layer;
use super::folder_database_path::folder_database_path;
use crate::builder::ProjectEnsureOutcome;
use crate::engine::Engine;
use ::builder::registry::{project_layer_of, ProjectKind};
use ::server_core::anchor::nearest_index_root_in;
use ::server_core::anchor::server_data_folder;
use ::server_core::projects::folder_key;
use ::server_core::protocol::QueuePlace;
use ::store::location::is_initialized_in;
use ::store::Store;
use std::path::{Path, PathBuf};

pub(super) enum CliRoot {
    Ready(PathBuf),
    Updating(PathBuf),
    Building(PathBuf),
    OverCeiling(PathBuf, usize),
    Missing,
}

impl CliRoot {
    pub(super) fn after_wait(self, engine: &Engine, folder: Option<&str>, timeout: Option<&str>) -> Self {
        let Self::Updating(root) = self else { return self };
        let Some(builder) = engine.builder.as_deref() else { return Self::Updating(root) };
        let key = folder_key(&root, folder);
        crate::builder::ask_for_queued_job(builder, &root, key.as_deref());
        let bound = std::time::Duration::from_millis(::tool_support::checkpoint::resolve_fresh_timeout_ms(timeout));
        if super::await_layer_caught_up::await_layer_caught_up(
            || engine.overlay_built_on_disk(&root, key.as_deref()) == Some(true)
                && !engine.overlay_updating(&root, key.as_deref()),
            bound,
        ) {
            Self::Ready(root)
        } else {
            Self::Updating(root)
        }
    }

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
            if is_initialized_in(root, folder) {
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
        server_folder: Option<&str>,
    ) -> Self {
        if ensure && engine.builder.is_none() {
            return Self::Ready(root);
        }
        let path = folder_database_path(&root, folder, server_folder);
        let rebuild = Store::needs_rebuild(&path);
        let Some(builder) = engine.builder.as_deref().filter(|_| ensure) else {
            return if rebuild { Self::Building(root) } else { Self::Ready(root) };
        };
        let key = folder_key(&root, folder);
        let key = key.as_deref();
        if rebuild {
            return Self::rebuild_root(engine, builder, root, key);
        }
        match engine.registered_overlay_open(&root, &root, key, false) {
            Some(Some(_)) => {
                let updating = engine.overlay_updating(&root, key);
                engine.ensure_start(&root, &root, key);
                if updating { Self::Updating(root) } else { Self::Building(root) }
            }
            Some(None) if engine.overlay_updating(&root, key) => {
                engine.ensure_start(&root, &root, key);
                Self::Updating(root)
            }
            None if matches!(Store::open_reader(&path).and_then(|store| store.write_count()), Ok(0))
                && matches!(builder.queue_place_in(&root, key, true), Some(QueuePlace::Queued { .. } | QueuePlace::Running)) =>
            {
                Self::Building(root)
            }
            _ => Self::Ready(root),
        }
    }

    fn rebuild_root(engine: &Engine, builder: &dyn crate::builder::ProjectBuilder, root: PathBuf, key: Option<&str>) -> Self {
        if engine.state_dir.as_deref().and_then(|state| project_layer_of(state, &root))
            .is_some_and(|layer| layer.kind == ProjectKind::Overlay)
        {
            engine.ensure_start(&root, &root, key);
            return Self::Building(root);
        }
        match builder.ensure_in(&root, &root, key) {
            ProjectEnsureOutcome::Building { root } => Self::Building(root),
            ProjectEnsureOutcome::OverCeiling { root, levels } => Self::OverCeiling(root, levels),
            _ => Self::Ready(root),
        }
    }

    fn pick_with(engine: &Engine, start: &Path, exact: bool, folder: Option<&str>, ensure: bool) -> Self {
        if let Some(root) = first_build_root(start, exact, folder) {
            return Self::Building(root);
        }
        let disk = if exact {
            is_initialized_in(start, folder).then(|| start.to_path_buf())
        } else {
            nearest_index_root_in(start, folder)
        };
        if let Some(root) = disk {
            return Self::disk_root(engine, root, folder, ensure, server_data_folder().as_deref());
        }
        let Some(state) = &engine.state_dir else {
            return Self::Missing;
        };
        if ensure && engine.builder.is_none() {
            return Self::Missing;
        };
        let mut candidates = start.ancestors().take(if exact { 1 } else { usize::MAX });
        let Some((root, kind)) = candidates.find_map(|dir| project_layer_of(state, dir).map(|r| (dir, r.kind))) else {
            return first_call_own_layer(engine, start, folder, ensure);
        };
        let Some(builder) = engine.builder.as_deref().filter(|_| ensure) else {
            return Self::Building(root.to_path_buf());
        };
        let key = folder_key(root, folder);
        if kind == ProjectKind::Overlay {
            engine.ensure_start(root, root, key.as_deref());
            return Self::Building(root.to_path_buf());
        }
        match builder.ensure_in(root, root, key.as_deref()) {
            ProjectEnsureOutcome::Building { root } | ProjectEnsureOutcome::Ready { root } => Self::Building(root),
            ProjectEnsureOutcome::OverCeiling { root, levels } => Self::OverCeiling(root, levels),
            ProjectEnsureOutcome::None { .. } => Self::Missing,
        }
    }
}
