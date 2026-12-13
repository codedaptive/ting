//! Resolve a request’s index folder and manage that folder’s writer and rebuild locks.

mod folder;
mod reader;
mod writer;
pub use folder::{folder_key, index_folder, lock_path_in};
pub use reader::{is_rebuild_in_progress_in, read_writer_lock_in};
pub use writer::{mark_writer_ready_in, release_writer_lock_in, try_acquire_writer_lock_in};

#[cfg(feature = "test-support")]
pub mod live_holder;
