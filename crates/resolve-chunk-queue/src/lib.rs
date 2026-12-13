//! Chunk queue for reference resolution.

mod chunk_queue;
mod chunk_queue_close;
mod chunk_queue_forget;
mod chunk_queue_new;
mod chunk_queue_push;
mod queue_state;
mod to_worker;

pub use chunk_queue::ChunkQueue;
pub use to_worker::ToWorker;
pub use queue_state::QueueState;
