use std::path::Path;

use super::{layer_path, layers_dir, ProjectLayer};

pub(crate) fn list_project_layers(state_dir: &Path) -> Vec<ProjectLayer> {
    let Ok(entries) = std::fs::read_dir(layers_dir(state_dir)) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().ends_with(".json"))
        .filter_map(|entry| {
            let path = entry.path();
            let layer: ProjectLayer = serde_json::from_slice(&std::fs::read(&path).ok()?).ok()?;
            (layer_path(state_dir, &layer.root) == path).then_some(layer)
        })
        .collect()
}
