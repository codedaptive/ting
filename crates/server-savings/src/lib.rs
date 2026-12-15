//! Credit a source version once per client and append one estimate for each tool answer.

mod config;
mod files;

use chrono::{SecondsFormat, Utc};
use serde_json::json;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tool_protocol::SavingsSession;

type Credits = HashSet<(String, String)>;

/// One account per MCP session or control connection. Named accounts share their keys on disk.
pub struct Account {
    state: PathBuf,
    key: String,
    visible: bool,
    credits: Mutex<Credits>,
}

impl Account {
    /// Use the server's state directory and optional configuration file, and the client's own switches.
    pub fn new(state: &Path, config: Option<&Path>, key: Option<&str>, enabled: bool) -> Self {
        let key = key.filter(|s| !s.is_empty() && !s.contains(['/', '\\', ':', '\0']) && !s.contains(".."));
        let visible = config.and_then(config::setting).unwrap_or(enabled || key.is_some());
        Self {
            state: state.to_owned(),
            key: key.unwrap_or_default().into(),
            visible,
            credits: Mutex::default(),
        }
    }
}

impl SavingsSession for Account {
    fn counts(&self) -> bool {
        !self.key.is_empty()
    }

    fn line_on(&self) -> bool {
        self.visible
    }

    fn credit(&self, files: &[(String, String)]) -> Vec<String> {
        let mut seen = self.credits.lock().unwrap_or_else(|e| e.into_inner());
        if self.counts() {
            return files::credit(&self.state, &self.key, files);
        }
        newly_credited(&mut seen, files)
    }

    fn record(&self, folder: &Path, verb: &str, output_tokens: u64, baseline_tokens: u64) {
        let line = json!({
            "time": Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
            "folder": folder.to_string_lossy(), "verb": verb,
            "output_tokens": output_tokens, "baseline_tokens": baseline_tokens,
            "session": self.key
        });
        let _ = files::append(&self.state, format!("{line}\n").as_bytes());
    }
}

fn newly_credited(seen: &mut Credits, files: &[(String, String)]) -> Vec<String> {
    files.iter().filter(|pair| seen.insert((*pair).clone())).map(|(path, _)| path.clone()).collect()
}
