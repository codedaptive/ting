use std::path::{Path, PathBuf};
use tool_protocol::contracts::TestSavings;

use serde_json::json;
use tool_protocol::SavingsSession;

use tool_support_savings::count_tokens_saved;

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
        assert_eq!(session.map(|s| s.records.into_inner().unwrap()).unwrap_or_default(), expected_records, "{name}");
    }
}
