use std::time::Duration;

use ::index_project::{open_hold_search, sync_project_with_store};
use ::shared::test_support::TempDir;
use ::source_files_validation::PROJECT_CONFIG_FILENAME;
use ::store_location::database_path;
use ::store_location::DATABASE_FILENAME;
use ::store_handle::Store;
use ::store_kit::StoreError;
use ::index_project::build_project_index;
use ::watcher::ChangeSet;
use ::index_types::IndexOptions;
use ::search_sidecar::search_sidecar_path;

mod borrowed;
mod errors;
mod pinned;

pub(crate) fn cases(cases: &mut crate::Cases) {
    borrowed::cases(cases);
    errors::cases(cases);
    pinned::cases(cases);
}
