use std::fs::FileType;
use std::path::PathBuf;

use super::TingEntry;

pub(super) struct PlannedEntry {
    pub(super) kind: TingEntry,
    pub(super) path: PathBuf,
    pub(super) file_type: FileType,
}
