use std::path::Path;

use super::{load_project_watch_with, ProjectWatch};
use crate::DiskFileSource;

pub fn load_project_watch(root: &Path) -> ProjectWatch {
    load_project_watch_with(&DiskFileSource, root)
}
