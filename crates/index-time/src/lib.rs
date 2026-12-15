//! Clock readings shared by the indexer and watcher.

mod elapsed_ms;
mod epoch_ms;

pub use elapsed_ms::elapsed_ms;
pub use epoch_ms::epoch_ms;
