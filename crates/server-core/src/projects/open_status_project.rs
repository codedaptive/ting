use super::{database_open_error, StatusOpenError, StatusProject};
use ::shared::git::canonical_path;
use ::store::location::database_path_in;
use ::store::{LayeredStore, OverlayBase, Store};
use std::path::{Path, PathBuf};

pub fn open_status_project(
    root: &Path,
    bases: &[PathBuf],
    folder: Option<&str>,
    sidecar_of: Option<&dyn Fn(&Path) -> PathBuf>,
) -> Result<StatusProject, StatusOpenError> {
    let root = canonical_path(root);
    let db_path = database_path_in(&root, folder);
    let db_of = |base: &Path| database_path_in(&canonical_path(base), folder);
    let open = |path: &Path| {
        Store::open_status_reader(path)
            .map_err(|err| StatusOpenError::of_store(database_open_error(path, &err), &err))
    };
    let layer = |path: &Path, below| {
        LayeredStore::open_status_reader(path, below)
            .map_err(|err| StatusOpenError::of_store(database_open_error(path, &err), &err))
    };
    let (store, search_sidecar) = match bases.split_last() {
        None => (open(&db_path)?, sidecar_of.map(|path| path(&db_path))),
        Some((bottom, upper)) => {
            let search_path = db_of(bottom);
            let mut below: Box<dyn OverlayBase> = Box::new(open(&search_path)?);
            for base in upper.iter().rev() {
                below = Box::new(layer(&db_of(base), below)?);
            }
            (layer(&db_path, below)?.into_store(), sidecar_of.map(|path| path(&search_path)))
        }
    };
    Ok(StatusProject { root, db_path, store, search_sidecar })
}
