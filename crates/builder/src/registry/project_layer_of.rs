//! Reading a root's layer record.
//! Proved by zit_base_and_kind_round_trip in crates/ccting/tests/sync/builder_register_project.rs.

use super::{layer_path, ProjectLayer};
use shared::git::canonical_path;
use std::path::Path;

/// The layer record of `root` (by its canonical path), or None when there is none, it cannot be read, it does not
/// parse, or it names another root. Takes no lock: layer records are replaced by rename, so each read sees a whole one.
pub fn project_layer_of(state_dir: &Path, root: &Path) -> Option<ProjectLayer> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    let text = std::fs::read_to_string(layer_path(state_dir, &canonical)).ok()?;
    serde_json::from_str::<ProjectLayer>(&text).ok().filter(|layer| layer.root == canonical)
}
