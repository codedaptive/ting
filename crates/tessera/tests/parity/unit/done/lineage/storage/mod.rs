mod judge_storage_tests;
mod read_storage_tests;
mod render_storage_report_tests;
mod search_files_of_tests;
mod storage_expected_steps_tests;
mod storage_record_tests;
mod storage_totals_tests;

use crate::done::lineage::storage::{StorageFile, StorageKind, StorageStep};
use crate::done::lineage::LineageRun;

fn run(name: &str, facts: &[(&str, &str)]) -> LineageRun {
    LineageRun {
        name: name.into(),
        facts: facts.iter().map(|&(key, value)| (key.into(), value.into())).collect(),
        steps: vec![],
        guidance: vec![],
        ninth: vec![],
        parent_moves: vec![],
    }
}

fn file(area: &str, name: &str, bytes: Option<u64>, kind: StorageKind) -> StorageFile {
    StorageFile { area: area.into(), name: name.into(), bytes, kind }
}

fn step(name: &str, files: Vec<StorageFile>, peak: Option<u64>) -> StorageStep {
    StorageStep { step: name.into(), files, pins: vec![], unread: vec![], peak }
}
