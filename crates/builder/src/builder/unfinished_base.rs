use std::path::Path;

use super::open_layer_base::open_layer_base;
use crate::folder::index_folder;
use crate::queue::{base_unfinished, BaseNeed};
use crate::registry::{project_layer_of, ProjectKind};
use ::store::location::database_path_in;
use ::store::{LayeredStore, StateRead, Store};

pub(super) fn unfinished_base(dir: &Path, base: &(String, Option<String>)) -> Option<BaseNeed> {
    let root = Path::new(&base.0);
    let Some(layer) = project_layer_of(dir, root).filter(|layer| layer.kind == ProjectKind::Overlay) else {
        return base_unfinished(base);
    };
    let folder = base.1.as_deref();
    let path = database_path_in(root, index_folder(folder).as_deref());
    let build = Some(BaseNeed::Build(ProjectKind::Overlay));
    if !path.is_file() || Store::needs_rebuild(&path) {
        return build;
    }
    let Ok(below) = open_layer_base(dir, Path::new(&layer.base), folder) else {
        return build;
    };
    match LayeredStore::open_reader(&path, below).and_then(|reader| reader.read_one_state(|_| Ok(()))) {
        Ok(StateRead::Read { states, .. } | StateRead::Unsettled { states }) => match states.first() {
            Some(own) if own.writes >= 1 && own.recorded_revision.as_deref().is_some_and(|commit| !commit.is_empty()) => None,
            _ => build,
        },
        Err(_) => build,
    }
}
