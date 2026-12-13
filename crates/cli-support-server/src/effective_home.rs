//! Home discovery shared by finite-command admission and machine-server release.

use super::serve_env::ServeEnv;
use std::path::PathBuf;

/// An injected home wins; otherwise the standard OS lookup also works when HOME is unset.
pub fn effective_home(env: &ServeEnv) -> Option<PathBuf> {
    env.home.clone().or_else(std::env::home_dir)
}
