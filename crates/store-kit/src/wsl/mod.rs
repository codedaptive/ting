//! Windows and WSL sharing one index on a Windows drive (the fork's `src/db/wsl-shared-index.ts`, with the WSL
//! detection it takes from `src/sync/watch-policy.ts`). A repo under `/mnt/<drive>/` can be indexed from both sides,
//! and SQLite's locking does not hold across the bridge, so WSL's connection fails with a bare I/O error. These
//! files turn that error into the instruction to give WSL its own index.

mod detect_wsl;
mod is_sqlite_io_error;
mod is_windows_drive_mount;
mod is_wsl_windows_drive;
mod to_wsl_shared_index_error;
mod wsl_shared_index_error;
pub use is_wsl_windows_drive::is_wsl_windows_drive;
pub(crate) use to_wsl_shared_index_error::to_wsl_shared_index_error;
pub use wsl_shared_index_error::WslSharedIndexError;
