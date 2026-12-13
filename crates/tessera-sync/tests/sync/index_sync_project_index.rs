use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ::shared::test_support::TempDir;
use ::store_location::database_path;
use ::store_location::DATABASE_FILENAME;
use ::store_handle::Store;
use ::index_project::build_project_index;
use ::index_project::sync_project_index;
use ::index_types::IndexOptions;
use ::index_types::IndexPhase;
use ::search_sidecar::search_sidecar_path;
use ::search_writer::SearchWriter;

mod edits;
mod sidecar;

pub(crate) fn cases(cases: &mut crate::Cases) {
    edits::cases(cases);
    sidecar::cases(cases);
}
