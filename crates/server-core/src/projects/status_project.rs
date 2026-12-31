use ::store::Store;
use std::path::PathBuf;

pub struct StatusProject {
    pub root: PathBuf,
    pub db_path: PathBuf,
    pub store: Store,
    pub search_sidecar: Option<PathBuf>,
}
