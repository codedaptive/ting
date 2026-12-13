//! Compare filesystem metadata with the last indexed version before scheduling a sync.

mod is_file_state_current;
mod metadata_guard;

pub use is_file_state_current::is_file_state_current;
pub use metadata_guard::metadata_guard;
