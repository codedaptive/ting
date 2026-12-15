//! Detect installed harnesses using only the supplied home and search path.

use crate::{Harness, InstallEnv};

pub(super) fn detect_harnesses(env: &InstallEnv) -> Vec<Harness> {
    let home = &env.home;
    Harness::ALL.into_iter().filter(|harness| match harness {
        Harness::Claude => home.join(".claude.json").exists() || home.join(".claude").exists(),
        Harness::Codex => home.join(".codex").exists(),
        Harness::Grok => home.join(".grok").is_dir() || env.grok_on_path(),
        Harness::Cursor => false,
    }).collect()
}

impl InstallEnv {
    /// Grok's skill needs only a home folder. Its MCP commands need an executable on PATH.
    pub fn grok_on_path(&self) -> bool {
        let Some(path) = &self.path else { return false };
        let name = format!("grok{}", std::env::consts::EXE_SUFFIX);
        std::env::split_paths(path).any(|dir| {
            let Ok(meta) = self.cwd.join(dir).join(&name).metadata() else { return false };
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if meta.permissions().mode() & 0o111 == 0 {
                    return false;
                }
            }
            meta.is_file()
        })
    }
}
