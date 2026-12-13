//! Shared inputs, results and synthesis checks for one incremental sync.

mod check_synthesis;
mod open_synthesis;
mod sync_run;
mod sync_run_cancelled;
mod sync_run_synthesis_marks;
mod sync_synthesis_due;
mod synthesis_marks;

pub use check_synthesis::check_synthesis;
pub use open_synthesis::open_synthesis;
pub use sync_run::SyncRun;
pub use sync_synthesis_due::sync_synthesis_due;
pub use synthesis_marks::SynthesisMarks;

/// A sync result with the resolver’s store statistics.
pub type SyncResult = index_data::SyncResult<resolve_store_results::StoreResolution>;
