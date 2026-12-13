//! An in-memory SavingsSession stand-in for interface and tool tests.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tool_protocol::SavingsSession;

/// One ranked request for credit, including each path and content hash.
pub type Credit = Vec<(String, String)>;
/// The folder, verb, output tokens and baseline tokens reported for an answer.
type Record = (PathBuf, String, u64, u64);

/// A session that observes credit requests and answers without writing to disk.
#[derive(Default)]
pub struct TestSavings {
    pub counted: bool,
    pub line_on: bool,
    seen: Mutex<HashSet<(String, String)>>,
    pub credits: Mutex<Vec<Credit>>,
    pub records: Mutex<Vec<Record>>,
}

impl TestSavings {
    /// Start a counted session with the requested display setting and an empty history.
    pub fn new(line_on: bool) -> Self {
        Self {
            counted: true,
            line_on,
            ..Self::default()
        }
    }
}

impl SavingsSession for TestSavings {
    fn counts(&self) -> bool {
        self.counted
    }

    fn line_on(&self) -> bool {
        self.line_on
    }

    fn credit(&self, files: &[(String, String)]) -> Vec<String> {
        self.credits.lock().unwrap().push(files.to_vec());
        let mut seen = self.seen.lock().unwrap();
        files
            .iter()
            .filter(|pair| seen.insert((*pair).clone()))
            .map(|pair| pair.0.clone())
            .collect()
    }

    fn record(&self, folder: &Path, verb: &str, output: u64, baseline: u64) {
        self.records
            .lock()
            .unwrap()
            .push((folder.to_owned(), verb.into(), output, baseline));
    }
}
