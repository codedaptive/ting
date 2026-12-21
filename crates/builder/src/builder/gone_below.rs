use std::collections::HashSet;
use std::path::Path;

use crate::folder::is_absent;
use crate::registry::{project_layer_of, ProjectKind};

pub(super) fn gone_below(state_dir: &Path, root: &Path) -> Option<String> {
    let mut seen = HashSet::new();
    let mut layer = project_layer_of(state_dir, root)?;
    while layer.kind == ProjectKind::Overlay && seen.insert(layer.root) {
        let base = Path::new(&layer.base);
        if seen.contains(&layer.base) {
            return None;
        }
        if is_absent(base) {
            return Some(layer.base);
        }
        layer = project_layer_of(state_dir, base)?;
    }
    None
}
