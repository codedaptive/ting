use crate::SavingsSession;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub type Credit = Vec<(String, String)>;
pub type Record = (PathBuf, String, u64, u64);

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

/// Check an empty account, including the history visible to its owner after two answers.
pub fn savings_session(
    session: &dyn SavingsSession,
    counted: bool,
    visible: bool,
    records: impl FnOnce() -> Vec<Record>,
) {
    assert_eq!((session.counts(), session.line_on()), (counted, visible));
    if counted {
        let files = [("b".into(), "1".into()), ("a".into(), "1".into())];
        assert!(session.credit(&[]).is_empty());
        assert_eq!(session.credit(&files), ["b", "a"]);
        assert!(session.credit(&files).is_empty());
        assert_eq!(session.credit(&[("a".into(), "2".into())]), ["a"]);
    }
    let folder = Path::new("/repo");
    session.record(folder, "search", 1, 2);
    session.record(folder, "node", 0, 0);
    assert_eq!(
        records(),
        [
            (folder.to_owned(), "search".into(), 1, 2),
            (folder.to_owned(), "node".into(), 0, 0)
        ]
    );
}
