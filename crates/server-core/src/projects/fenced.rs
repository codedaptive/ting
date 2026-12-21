use super::project_id::ProjectId;
use super::ProjectTable;
use std::path::PathBuf;

pub(super) fn fenced(table: &ProjectTable, id: &ProjectId, stack: &[PathBuf]) -> bool {
    table.fences.contains(id) || table.file_fences.iter().any(|file| stack.contains(file))
}
