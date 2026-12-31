use ::server_core::projects::ProjectHandle;

use super::NotIndexedCounts;
use crate::folder::{is_partial_index, unheld_path_counts};
use crate::project::IndexedProject;

pub fn unheld_paths(project: &IndexedProject) -> NotIndexedCounts {
    if !is_partial_index(project) {
        return NotIndexedCounts::default();
    }
    unheld_path_counts(project.root()).unwrap_or_default()
}
