//! `stamp_index_build`: the build stamp a successful full index leaves in the store's metadata.

use index_data::IndexResult;
use index_git::{INDEXED_WITH_EXTRACTION_VERSION_KEY, INDEXED_WITH_VERSION_KEY};

/// The fork's build stamp (`4fdda779`, `src/index.ts`:903-907): when `result` succeeded with at least one file
/// indexed, calls `write` with `INDEXED_WITH_VERSION_KEY` and this package's version, then with
/// `INDEXED_WITH_EXTRACTION_VERSION_KEY` and `EXTRACTION_VERSION`; otherwise calls nothing. Only a full index
/// stamps: a sync re-extracts a subset of the files, so it must not claim the whole store is at the current
/// extraction version.
pub(crate) fn stamp_index_build(result: &IndexResult<impl Sized>, write: &mut dyn FnMut(&str, &str)) {
    if !result.success || result.files_indexed == 0 {
        return;
    }
    write(INDEXED_WITH_VERSION_KEY, env!("CARGO_PKG_VERSION"));
    write(INDEXED_WITH_EXTRACTION_VERSION_KEY, &extract_base_records::EXTRACTION_VERSION.to_string());
}
