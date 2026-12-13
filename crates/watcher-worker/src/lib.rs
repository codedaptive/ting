//! Waits for notifications or the next deadline and exits on stop, degradation or disconnect.

mod run_worker;
mod worker_message;
pub use run_worker::run_worker;
pub use worker_message::WorkerMessage;
use watcher_events::WatchState;
