use crate::paths::{create_private_dir, layer_path};
use crate::records::write_record;
use serde::{Deserialize, Serialize};
use shared_paths::canonical_path;
use std::io;
use std::path::Path;
use store::schema::{LAYER_KIND_INDEX, LAYER_KIND_OVERLAY};

/// The kind of a registered root's index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub enum ProjectKind {
    /// An index of its own.
    Index,
    /// A layer over its base's index.
    Overlay,
}

impl From<ProjectKind> for String {
    fn from(kind: ProjectKind) -> Self {
        match kind {
            ProjectKind::Index => LAYER_KIND_INDEX,
            ProjectKind::Overlay => LAYER_KIND_OVERLAY,
        }
        .to_owned()
    }
}

/// `LAYER_KIND_INDEX` and `LAYER_KIND_OVERLAY` map to their kinds; any other value is an error naming it.
impl TryFrom<String> for ProjectKind {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            LAYER_KIND_INDEX => Ok(ProjectKind::Index),
            LAYER_KIND_OVERLAY => Ok(ProjectKind::Overlay),
            _ => Err(format!("unknown project kind {value:?}")),
        }
    }
}

/// A root registered over a base: its canonical root, its kind, and its base (the base's canonical root as the
/// caller passed it, stored as given). Kept in a file of its own under `project-layers/` (`layer_path`), not in the
/// record, so the record and the projects list keep the fork's shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectLayer {
    pub root: String,
    pub kind: ProjectKind,
    pub base: String,
}

/// The layer record of `root` (by its canonical path), or None when there is none, it cannot be read, it does not
/// parse, or it names another root. Takes no lock: layer records are replaced by rename, so each read sees a whole one.
pub fn project_layer_of(state_dir: &Path, root: &Path) -> Option<ProjectLayer> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    let text = std::fs::read_to_string(layer_path(state_dir, &canonical)).ok()?;
    serde_json::from_str::<ProjectLayer>(&text).ok().filter(|layer| layer.root == canonical)
}

/// Some: writes `layer` atomically (`write_record`) to the root's `layer_path`, creating its folder (0700 on unix)
/// first.
/// None: removes that file; a missing file is fine. Any other failure is returned.
pub(crate) fn store_layer(state_dir: &Path, canonical_root: &str, layer: Option<&ProjectLayer>) -> io::Result<()> {
    let file = layer_path(state_dir, canonical_root);
    match layer {
        Some(layer) => {
            if let Some(dir) = file.parent() {
                create_private_dir(dir)?;
            }
            write_record(&file, layer)
        }
        None => match std::fs::remove_file(&file) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        },
    }
}
