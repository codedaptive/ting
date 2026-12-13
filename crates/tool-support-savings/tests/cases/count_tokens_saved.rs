use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::json;
use server_core::savings::SavingsSession;

use tool_support_savings::count_tokens_saved;

/// A session that credits every file offered and keeps what it was given.
pub(super) struct TestSavings {
    pub line_on: bool,
    pub credits: Mutex<Vec<Vec<(String, String)>>>,
    pub records: Mutex<Vec<(PathBuf, String, u64, u64)>>,
}

impl TestSavings {
    pub fn new(line_on: bool) -> Self {
        Self { line_on, credits: Mutex::default(), records: Mutex::default() }
    }

    pub fn records(&self) -> Vec<(PathBuf, String, u64, u64)> {
        self.records.lock().map(|records| records.clone()).unwrap_or_default()
    }
}

impl SavingsSession for TestSavings {
    fn counts(&self) -> bool {
        true
    }
    fn line_on(&self) -> bool {
        self.line_on
    }
    fn credit(&self, files: &[(String, String)]) -> Vec<String> {
        self.credits.lock().expect("credits").push(files.to_vec());
        files.iter().map(|(path, _)| path.clone()).collect()
    }
    fn record(&self, folder: &Path, verb: &str, output_tokens: u64, baseline_tokens: u64) {
        self.records.lock().expect("records").push((
            folder.to_path_buf(),
            verb.to_string(),
            output_tokens,
            baseline_tokens,
        ));
    }
}

#[test]
fn count_tokens_saved_records_every_answer_and_gives_no_line_without_a_baseline() {
    let root = Path::new("/project");
    let zeros = json!({"files": 0, "baseline_chars": 0, "output_chars": 0, "baseline_tokens": 0,
                       "output_tokens": 0, "tokens_saved": 0, "percent": 0});
    // (name, session line switch or no session, output, expected saved, expected records)
    let rows = [
        ("no session", None, "abcdef", zeros.clone(), vec![]),
        (
            "switch on, no files",
            Some(true),
            "abcdef",
            json!({"files": 0, "baseline_chars": 0, "output_chars": 6, "baseline_tokens": 0,
                   "output_tokens": 2, "tokens_saved": 0, "percent": 0}),
            vec![(PathBuf::from("/project"), "search".to_string(), 2, 0)],
        ),
        (
            "switch off, empty answer",
            Some(false),
            "",
            zeros,
            vec![(PathBuf::from("/project"), "search".to_string(), 0, 0)],
        ),
        (
            "scalar values, not bytes",
            Some(true),
            "café",
            json!({"files": 0, "baseline_chars": 0, "output_chars": 4, "baseline_tokens": 0,
                   "output_tokens": 1, "tokens_saved": 0, "percent": 0}),
            vec![(PathBuf::from("/project"), "search".to_string(), 1, 0)],
        ),
    ];
    for (name, line_on, output, expected_saved, expected_records) in rows {
        let session = line_on.map(TestSavings::new);
        let counted =
            count_tokens_saved(root, &[], output, "search", session.as_ref().map(|s| s as &dyn SavingsSession));
        assert_eq!(counted.line, None, "{name}");
        assert_eq!(counted.saved, expected_saved, "{name}");
        assert_eq!(session.map(|s| s.records()).unwrap_or_default(), expected_records, "{name}");
    }
}
