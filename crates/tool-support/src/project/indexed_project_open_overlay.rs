use std::path::{Path, PathBuf};

use ::store::location::database_path;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    pub fn open_overlay(overlay_root: &Path, bases: &[PathBuf]) -> Result<IndexedProject, String> {
        IndexedProject::open_overlay_at(overlay_root, bases, &database_path)
    }
}
