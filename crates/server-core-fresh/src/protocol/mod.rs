//! How a tool requests a fresh index and follows a sync that is still running.

mod fresh_sync;
mod fresh_sync_error;
mod fresh_sync_race;
pub use fresh_sync::FreshSync;
pub use fresh_sync_error::FreshSyncError;
pub use fresh_sync_race::FreshSyncRace;
