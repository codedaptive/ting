use std::path::Path;

use super::layer_finished::layer_finished;
use crate::registry::{project_layer_of, ProjectKind};

pub(super) fn unfinished_base(dir: &Path, base: &(String, Option<String>)) -> Option<ProjectKind> {
    let root = Path::new(&base.0);
    if project_layer_of(dir, root).is_some_and(|layer| layer.kind == ProjectKind::Overlay) {
        return (!layer_finished(dir, root, base.1.as_deref())).then_some(ProjectKind::Overlay);
    }
    crate::queue::base_unfinished(base).then_some(ProjectKind::Index)
}
