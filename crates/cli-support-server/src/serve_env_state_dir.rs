//! `ServeEnv::state_dir_for_serve`.

use super::command_state_dir::command_state_dir;
use super::serve_env::ServeEnv;
use std::io::Write;
use std::path::{Path, PathBuf};

impl ServeEnv {
    /// The state dir `serve --mcp` reaches the machine server through, decided exactly as a command decides it
    /// (`command_state_dir`, over this environment's values): a set `CCTING_NO_DAEMON` writes its one
    /// "ignored" line on `err` (server spec rule 42), and a state dir that cannot be named is Err with the
    /// sentence naming the bad value or the missing home (rule 43); the caller prints it and exits 1.
    pub fn state_dir_for_serve(&self, err: &mut dyn Write) -> Result<PathBuf, String> {
        let env = |name: &str| match name {
            "CCTING_NO_DAEMON" => self.no_daemon.clone(),
            "CCTING_STATE_DIR" => self.state_dir.clone(),
            "XDG_STATE_HOME" => self.xdg_state_home.clone(),
            "HOME" => self.home.as_deref().and_then(Path::to_str).map(String::from),
            _ => None,
        };
        command_state_dir(&env, err)
    }
}
