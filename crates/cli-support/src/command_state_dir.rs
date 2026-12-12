use ::server_host::daemon::state_dir;
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn command_state_dir(
    env: &dyn Fn(&str) -> Option<String>,
    home: Option<&Path>,
    err: &mut dyn Write,
) -> Result<PathBuf, String> {
    if env("CCTING_NO_DAEMON").is_some() {
        let _ = writeln!(err, "CCTING_NO_DAEMON is ignored: this command answers through the Ting server.");
    }
    state_dir(
        env("CCTING_STATE_DIR").as_deref(),
        env("XDG_STATE_HOME").as_deref(),
        home,
    )
}
