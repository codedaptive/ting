use std::path::Path;

pub fn layer_folder(path: &Path) -> &Path {
    path.parent().map(|parent| parent.parent().unwrap_or(parent)).unwrap_or(path)
}
