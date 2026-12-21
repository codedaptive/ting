use std::collections::HashSet;
use std::path::Path;

use crate::folder::is_absent;
use crate::registry::{project_layer_of, ProjectKind};
use ::shared::git::canonical_path;

pub(super) fn gone_below(state_dir: &Path, root: &Path) -> Option<String> {
    let mut seen = HashSet::new();
    let mut layer = project_layer_of(state_dir, root)?;
    while layer.kind == ProjectKind::Overlay && seen.insert(layer.root) {
        let base = canonical_path(Path::new(&layer.base));
        if is_absent(&base) {
            return Some(base.display().to_string());
        }
        layer = project_layer_of(state_dir, &base)?;
    }
    None
}
