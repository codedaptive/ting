//! `WslSharedIndexError`: an I/O failure on an index that Windows Ting most likely shares with WSL (the fork's
//! `WslSharedIndexError` in `src/db/wsl-shared-index.ts`).

use std::fmt;
use std::path::PathBuf;

use ::shared::PROGRAM_NAME;

use graph_data::DEFAULT_INDEX_DIR;
use crate::WSL_INDEX_DIR;

/// A SQLite I/O error on the default-named index of a project on a Windows drive under WSL. Across the 9p/DrvFs
/// bridge SQLite's file locking and its `-shm` shared memory do not hold between the two systems, so WSL's
/// connection fails with a bare "disk I/O error" (issue #995). The message tells the user to give WSL its own
/// index. It keeps the Kit's message for the failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WslSharedIndexError {
    /// The Kit's message for the failure, which carries SQLite's "disk I/O error".
    pub reason: String,
    /// The index's data directory (the folder holding `ccting.db`).
    pub data_dir: PathBuf,
}

impl fmt::Display for WslSharedIndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} on the Ting index at {}\n\
             This project is on a Windows drive, where SQLite's file locking doesn't work across the Windows/WSL \
             boundary, so this usually means Ting on Windows is using the same index. Windows and WSL can't \
             share one index on a Windows drive; give WSL its own:\n  \
             1. Set CCTING_DIR={WSL_INDEX_DIR} in the WSL environment (your shell profile, or the env of the \
             MCP server your agent starts).\n  \
             2. Run \"{PROGRAM_NAME} init\" in WSL to build that index. Windows keeps using {DEFAULT_INDEX_DIR}.",
            self.reason,
            self.data_dir.display(),
        )
    }
}

impl std::error::Error for WslSharedIndexError {}
