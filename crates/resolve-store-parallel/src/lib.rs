//! Run the parallel store driver with one reader and resolver per worker.

mod chunk_runner;
mod pool_worker;
mod resolve_chunk;
mod resolve_store_references_parallel;
mod store_chunk_runner;
mod store_worker;

pub use resolve_store_references_parallel::resolve_store_references_parallel;
