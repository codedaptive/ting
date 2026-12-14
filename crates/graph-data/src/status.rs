/// Present while an index copied in from a sibling has not finished its catch-up (server spec rule 55): its answers
/// name the sibling's state until then. Its value is the stamp it was set at, in milliseconds since the epoch, in
/// decimal. `Store::mark_copied_in` writes it; the first finished job deletes it (`Store::finish_index_job`,
/// `Store::finish_index_job_removing`), as does `Store::record_caught_up`.
pub const COPIED_IN_KEY: &str = "copied_in";

/// Present while an index job has started and not finished (server spec rule 56); its value is the start stamp in
/// milliseconds since the epoch, in decimal. `Store::begin_index_job` writes it in the job's first write;
/// `Store::finish_index_job` deletes it in the same write that raises the write count (`WRITE_COUNT_KEY`).
pub const INDEX_INCOMPLETE_KEY: &str = "index_incomplete";

/// Its value is the revision the index was last brought up to date at (server spec rules 11 and 52). The index
/// crate re-exports it (crates/index/src/git_state/indexed_at_commit_key.rs) and its builds and syncs write the
/// value; the store reads it for `LayerStamps` and refuses a removal list that names it.
pub const INDEXED_AT_COMMIT_KEY: &str = "indexed_at_commit";

/// Its value is the number of index jobs (cold build, sync, catch-up, fold) finished on this index, in decimal
/// (server spec rule 52). It starts at 0 and an index without the row reads 0. `Store::finish_index_job` raises it by
/// one in the same write as the job's finishing rows; `Store::write_count` reads it.
pub const WRITE_COUNT_KEY: &str = "write_count";

use crate::IndexCompletion;

/// A stack's completion from its layers' (server spec rules 52 and 56): `Incomplete` when any layer is `Incomplete`,
/// else `Unrecorded` when any layer is `Unrecorded`, else `Complete`. No layers answers `Unrecorded`: nothing records
/// a finished job. Layer order does not matter.
pub fn stack_completion(layers: impl IntoIterator<Item = IndexCompletion>) -> IndexCompletion {
    let mut any_layer = false;
    let mut any_unrecorded = false;
    for layer in layers {
        any_layer = true;
        match layer {
            IndexCompletion::Incomplete => return IndexCompletion::Incomplete,
            IndexCompletion::Unrecorded => any_unrecorded = true,
            IndexCompletion::Complete => {}
        }
    }
    if any_layer && !any_unrecorded {
        IndexCompletion::Complete
    } else {
        IndexCompletion::Unrecorded
    }
}
