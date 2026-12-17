//! Credit a source version once per client and append one estimate for each tool answer.

mod config;
mod files;

use chrono::{SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime};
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
        let record = Record {
            time: Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
            folder: folder.to_string_lossy().into_owned(),
            verb: verb.into(),
            output_tokens,
            baseline_tokens,
            session: self.key.clone(),
        };
        if let Ok(mut line) = serde_json::to_vec(&record) {
            line.push(b'\n');
            let _ = files::append(&self.state, &line);
        }
    }
}

fn newly_credited(seen: &mut Credits, files: &[(String, String)]) -> Vec<String> {
    files.iter().filter(|pair| seen.insert((*pair).clone())).map(|(path, _)| path.clone()).collect()
}

#[derive(Serialize, Deserialize)]
struct Record {
    time: String,
    folder: String,
    verb: String,
    output_tokens: u64,
    baseline_tokens: u64,
    session: String,
}

/// Visit each valid answer in the closed period ending at `now`, including zero savings.
/// Missing generations contribute nothing. Other read errors stop the report.
pub fn read_estimates(
    state: &Path,
    now: SystemTime,
    period: Duration,
    visit: &mut dyn FnMut(String, u64),
) -> std::io::Result<()> {
    files::records(state, |record| {
        let Ok(time) = chrono::DateTime::parse_from_rfc3339(&record.time) else { return };
        if now.duration_since(time.into()).is_ok_and(|age| age <= period) {
            visit(record.folder, record.baseline_tokens.saturating_sub(record.output_tokens));
        }
    })
}
