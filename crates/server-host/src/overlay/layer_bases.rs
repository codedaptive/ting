use ::builder::registry::{ProjectKind, ProjectLayer};
use std::path::{Path, PathBuf};

const MAX_BASES: usize = 8;

pub fn layer_bases(root: &Path, layer_of: impl Fn(&Path) -> Option<ProjectLayer>) -> Vec<PathBuf> {
    let mut bases: Vec<PathBuf> = Vec::new();
    while bases.len() < MAX_BASES {
        let at = bases.last().map_or(root, PathBuf::as_path);
        match layer_of(at) {
            Some(layer) if layer.kind == ProjectKind::Overlay => bases.push(PathBuf::from(layer.base)),
            _ => break,
        }
    }
    bases
}
