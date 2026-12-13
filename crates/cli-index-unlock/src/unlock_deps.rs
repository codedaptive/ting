//! `UnlockDeps`: what `run_unlock` reaches outside itself.

use cli_index_holder::LockRepair;
use std::path::{Path, PathBuf};

/// The project resolution (path argument, cwd), the initialized check and the lock repair `run_unlock` calls;
/// `unlock_command` passes the real ones, the unit tests fakes.
pub struct UnlockDeps<'a> {
    pub resolve: &'a dyn Fn(Option<&str>, &Path) -> PathBuf,
    pub initialized: &'a dyn Fn(&Path) -> bool,
    pub repair: &'a dyn Fn(&Path) -> std::io::Result<LockRepair>,
}
