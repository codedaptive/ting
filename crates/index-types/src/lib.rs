//! The settings, progress and results shared by builds and syncs.

mod elapsed_ms;
mod index_options;
mod new_index_result;
mod now_ms;
mod parallel_resolve_from_env;
mod pool_shape;
mod resolve_workers_from_env;
mod with_cancel_mirror;
mod with_cancel_mirror_waiting;

pub use elapsed_ms::elapsed_ms;
pub use index_options::IndexOptions;
pub use new_index_result::new_index_result;
pub use now_ms::now_ms;
pub use pool_shape::pool_shape;
pub use with_cancel_mirror::with_cancel_mirror;

/// A build result with the resolver’s store statistics.
pub type IndexResult = index_data::IndexResult<resolve_store_results::StoreResolution>;

/// The outcome of resolving stored references.
pub type ResolutionOutcome = index_data::ResolutionOutcome<resolve_store_results::StoreResolution>;
