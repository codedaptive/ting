use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ::shared::test_support::TempDir;
use ::source_files_validation::PROJECT_CONFIG_FILENAME;
use ::store_location::database_path;
use ::store_location::DATABASE_FILENAME;
use ::store_handle::Store;
use ::index_project::build_project_index;
use ::index_types::IndexOptions;
use ::index_types::IndexPhase;
use ::index_types::ResolutionOutcome;
use ::search_sidecar::search_sidecar_path;
use ::search_writer::SearchWriter;

use ::index_project::sync_project_index;

/// Writes `count` one-function Rust files into `root`.
fn write_files(root: &TempDir, count: usize) {
    for i in 0..count {
        std::fs::write(root.join(&format!("f{i:03}.rs")), format!("pub fn f{i}() {{}}\n")).unwrap();
    }
}

/// The `current` of every `Storing` report: the files written so far, once per store transaction.
fn storing(reports: &[::index_types::IndexProgress]) -> Vec<usize> {
    // A pulse (total 0, `IndexProgress`) is no store transaction.
    reports.iter().filter(|p| p.phase == IndexPhase::Storing && p.total > 0).map(|p| p.current).collect()
}

mod options;
mod failures;
mod transactions;

pub(crate) fn cases(cases: &mut crate::Cases) {
    options::cases(cases);
    failures::cases(cases);
    transactions::cases(cases);
}
