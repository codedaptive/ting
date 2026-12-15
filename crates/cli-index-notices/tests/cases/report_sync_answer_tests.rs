use cli_index_notices::report_sync_answer;
use cli_index_progress::IndexOptions;
use index_data::{IndexResult, IndexTimings, ResolutionOutcome, SyncResult};
use ::cli_support_terminal::ASCII_GLYPHS;

fn answer(success: bool, added: &[&str], resolution_error: Option<&str>) -> SyncResult {
    SyncResult { success, cancelled: false, files_checked: 0, added: added.iter().map(|f| (*f).into()).collect(),
        modified: vec![], removed: vec![], unchanged: 0, failed: vec![], nodes_removed: 0, edges_reattached: 0,
        references_resurrected: 0, warnings: vec![],
        extraction: IndexResult {
            files_skipped_unsupported: None, top_unsupported_extensions: None, success, cancelled: false, files_discovered: 0, files_indexed: 0,
            files_unsupported: 0, files_skipped: 0, files_errored: 0, nodes_created: 1234, edges_created: 0,
            references_stored: 0, errors: vec![], resolution: match resolution_error {
                Some(error) => ResolutionOutcome::Failed { error: error.into() },
                None => ResolutionOutcome::NotRun { reason: String::new() },
            }, timings: IndexTimings { total_ms: 1500.0, ..Default::default() },
            warnings: vec![] } }
}

#[test]
fn report_prints_the_summary_or_returns_the_failure_and_quiet_answers_with_the_status_alone() {
    let synced = answer(true, &["a.py"], None);
    let failed = answer(false, &[], Some("boom"));
    let rows: [(&str, &SyncResult, bool, Result<i32, &str>, &str); 4] = [
        ("success", &synced, false, Ok(0), "[OK] Synced 1 changed files\n[i] Added: 1 - 1,234 nodes in 1.5s\nDone\n"),
        ("failed", &failed, false, Err("boom"), ""),
        ("failed quiet", &failed, true, Ok(1), ""),
        ("success quiet", &synced, true, Ok(0), ""),
    ];
    for (name, answer, quiet, expected, stdout) in rows {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = report_sync_answer(answer, &IndexOptions { quiet, ..IndexOptions::default() }, &ASCII_GLYPHS, &mut out, &mut err);
        assert_eq!(status.map_err(|e| e.to_string()), expected.map_err(str::to_owned), "{name}: status");
        assert_eq!(String::from_utf8(out).unwrap(), stdout, "{name}: stdout");
        assert!(err.is_empty(), "{name}: stderr");
    }
}
