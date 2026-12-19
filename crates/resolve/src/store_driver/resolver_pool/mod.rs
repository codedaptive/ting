//! The read-only resolver worker pool: workers each resolve chunks of a batch on their own store reader.

mod batch_in_flight;
mod chunk_queue;
mod chunk_queue_close;
mod chunk_queue_forget;
mod chunk_queue_new;
mod chunk_queue_push;
mod chunk_runner;
mod exit_guard;
mod pool_batch;
mod pool_failed;
mod pool_message;
mod pool_worker;
mod queue_state;
mod resolve_chunk;
mod resolver_pool;
mod resolver_pool_begin_batch;
mod resolver_pool_drop;
mod resolver_pool_fail;
mod resolver_pool_finish_batch;
mod resolver_pool_forget_supertypes;
mod resolver_pool_resolve_batch;
mod resolver_pool_start;
mod resolver_pool_start_with;
mod resolver_pool_workers;
mod store_chunk_runner;
mod store_worker;
mod worker_inbox;
mod worker_inbox_recv;
use super::parallel_chunks::ChunkOut;
pub(crate) use batch_in_flight::BatchInFlight;
pub(crate) use pool_failed::PoolFailed;
pub(crate) use resolve_chunk::resolve_chunk;
pub(crate) use resolver_pool::ResolverPool;

#[cfg(test)]
mod chunk_queue_close_tests;
#[cfg(test)]
mod chunk_queue_forget_tests;
#[cfg(test)]
mod chunk_queue_push_tests;
#[cfg(test)]
mod exit_guard_tests;
#[cfg(test)]
pub(crate) mod failing_pool_test_support;
#[cfg(test)]
mod pool_failed_tests;
#[cfg(test)]
pub(super) mod pool_test_support;
#[cfg(test)]
mod pool_worker_tests;
#[cfg(test)]
mod resolve_chunk_tests;
#[cfg(test)]
mod resolver_pool_begin_batch_tests;
#[cfg(test)]
mod resolver_pool_drop_tests;
#[cfg(test)]
mod resolver_pool_fail_tests;
#[cfg(test)]
mod resolver_pool_finish_batch_tests;
#[cfg(test)]
mod resolver_pool_resolve_batch_tests;
#[cfg(test)]
mod resolver_pool_start_with_tests;
#[cfg(test)]
mod resolver_pool_tests;
#[cfg(test)]
mod resolver_pool_workers_tests;
#[cfg(test)]
mod store_chunk_runner_tests;
#[cfg(test)]
mod store_worker_tests;
#[cfg(test)]
mod worker_inbox_recv_tests;
