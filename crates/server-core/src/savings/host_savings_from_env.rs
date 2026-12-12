use super::{HostSavings, line_switch, savings_line_setting};
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

impl HostSavings {
    pub fn from_env(
        state_dir: Option<PathBuf>,
        env: &dyn Fn(&str) -> Option<String>,
        memory: Arc<Mutex<HashSet<(String, String)>>>,
        warn: &mut dyn Write,
    ) -> HostSavings {
        let session = env("CODETEAM_SESSION").unwrap_or_default();
        let file = savings_line_setting(
            env("XDG_CONFIG_HOME").as_deref(),
            env("HOME").as_deref().filter(|s| !s.is_empty()).map(Path::new),
            warn,
        );
        HostSavings {
            state_dir,
            line: line_switch(file, env("CCTING_TOKENS_SAVED").as_deref(), &session),
            session,
            memory,
        }
    }
}
