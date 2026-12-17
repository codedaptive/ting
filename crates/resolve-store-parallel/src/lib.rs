//! Run the parallel store driver with one reader and resolver per worker.

mod chunk_runner;
mod pool_worker;
mod resolve_chunk;
mod resolve_store_references_parallel;
mod store_chunk_runner;
mod store_worker;

pub use resolve_store_references_parallel::resolve_store_references_parallel;

/// Bind the graph reads and the store's row-id transaction to the same writer.
pub fn store_writer(store: &store_handle::Store) -> resolve_store_driver::ResolutionWriter<'_> {
    resolve_store_driver::ResolutionWriter {
        graph: store,
        scope: store,
        commit: Box::new(|edges, ids, failed| Ok(store.persist_resolve_batch(edges, ids, failed)?)),
    }
}
