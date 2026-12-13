//! Sets the last index job of a test project's index, for tests of answers that differ between a finished index and
//! an unfinished one (the `incomplete-index` completeness of SPEC-ting-server rule 56).

use std::path::Path;

/// Leaves the index under `root` with its last job finished (`finish_index_job`) when `finished`, or begun and never
/// finished (`begin_index_job`) when not.
pub fn set_index_job(root: &Path, finished: bool) {
    let writer = ::store::Store::open_writer(&::store::location::database_path(root)).unwrap();
    if finished {
        writer.finish_index_job(&::store::StoreBatch::default(), &[], 1_000).unwrap();
    } else {
        writer.begin_index_job(1_000).unwrap();
    }
    writer.close().unwrap();
}
