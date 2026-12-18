use super::first_build_root::first_build_root;
use crate::builder::ProjectEnsureOutcome;
use crate::engine::Engine;
use ::builder::registry::{project_layer_of, ProjectKind};
use ::server_core::anchor::nearest_index_root_in;
use ::server_core::projects::folder_key;
use ::store::location::is_initialized_in;
use std::path::{Path, PathBuf};

pub(super) enum CliRoot {
    Ready(PathBuf),
    Building(PathBuf),
    Missing,
}

impl CliRoot {
    pub(super) fn pick(engine: &Engine, start: &Path, exact: bool, folder: Option<&str>) -> Self {
        if let Some(root) = first_build_root(start, exact, folder) {
            return Self::Building(root);
        }
        let disk = if exact {
            is_initialized_in(start, folder).then(|| start.to_path_buf())
        } else {
            nearest_index_root_in(start, folder)
        };
        if let Some(root) = disk {
            return Self::on_disk(engine, root, folder);
        }
        let (Some(state), Some(builder)) = (&engine.state_dir, &engine.builder) else {
            return Self::Missing;
        };
        let mut candidates = start.ancestors().take(if exact { 1 } else { usize::MAX });
        let Some(root) = candidates.find(|dir| project_layer_of(state, dir).is_some()) else {
            return Self::Missing;
        };
        match builder.ensure_in(root, root, folder_key(root, folder).as_deref()) {
            ProjectEnsureOutcome::Building { root } | ProjectEnsureOutcome::Ready { root } => Self::Building(root),
            ProjectEnsureOutcome::None { .. } => Self::Missing,
        }
    }

    fn on_disk(engine: &Engine, root: PathBuf, folder: Option<&str>) -> Self {
        let path = ::store::location::database_path_in(&root, folder);
        if let Some(builder) = &engine.builder {
            if ::store::Store::needs_rebuild(&path) {
                if let ProjectEnsureOutcome::Building { root } =
                    builder.ensure_in(&root, &root, folder_key(&root, folder).as_deref())
                {
                    return Self::Building(root);
                }
            }
        }
        if engine
            .state_dir
            .as_ref()
            .and_then(|state| project_layer_of(state, &root))
            .is_some_and(|layer| layer.kind == ProjectKind::Overlay)
            && path.is_file()
            && ::store::Store::open_reader(&path).is_ok()
        {
            return Self::Building(root);
        }
        Self::Ready(root)
    }
}
