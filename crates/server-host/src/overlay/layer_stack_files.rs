use ::store::location::{database_path, database_path_in};
use std::path::{Path, PathBuf};

pub fn layer_stack_files(root: &Path, bases: &[PathBuf], key: Option<&str>) -> Vec<PathBuf> {
    std::iter::once(root)
        .chain(bases.iter().map(PathBuf::as_path))
        .map(|path| match key {
            None => database_path(path),
            Some(_) => database_path_in(path, key),
        })
        .collect()
}
