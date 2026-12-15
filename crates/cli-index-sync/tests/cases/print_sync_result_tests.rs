use cli_index_sync::print_sync_result;
use index_data::{IndexResult, IndexTimings, ResolutionOutcome, SyncResult};
use ::cli_support_terminal::ASCII_GLYPHS;

fn result() -> SyncResult {
    SyncResult { success: true, cancelled: false, files_checked: 0, added: vec![], modified: vec![],
        removed: vec![], unchanged: 0, failed: vec![], nodes_removed: 0, edges_reattached: 0,
        references_resurrected: 0, warnings: vec!["owner warning".into()],
        extraction: IndexResult {
            files_skipped_unsupported: None, top_unsupported_extensions: None, success: true, cancelled: false, files_discovered: 0, files_indexed: 0,
            files_unsupported: 0, files_skipped: 0, files_errored: 0, nodes_created: 0, edges_created: 0,
            references_stored: 0, errors: vec![], resolution: ResolutionOutcome::NotRun { reason: String::new() }, timings: IndexTimings { total_ms: 0.0, ..Default::default() }, warnings: vec![] } }
}

#[test]
fn unchanged_and_changed_successes_keep_the_pinned_text_and_owner_warnings() {
    let mut r = result();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    print_sync_result(&r, &ASCII_GLYPHS, &mut out, &mut err).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "[i] Already up to date\nDone\n");
    assert_eq!(String::from_utf8(err).unwrap(), "[!] owner warning\n");
    r.added.push("a.py".into()); r.modified.push("b.py".into()); r.removed.push("c.py".into());
    r.extraction.nodes_created = 1234; r.extraction.timings.total_ms = 1500.0;
    let mut out = Vec::new();
    print_sync_result(&r, &ASCII_GLYPHS, &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(),
        "[OK] Synced 3 changed files\n[i] Added: 1, Modified: 1, Removed: 1 - 1,234 nodes in 1.5s\nDone\n");
}

#[test]
fn unsuccessful_results_preserve_the_failure_and_never_print_a_success_summary() {
    for changed in [false, true] {
        let mut r = result(); r.success = false;
        r.extraction.resolution = ResolutionOutcome::Failed { error: "resolution failed".into() };
        if changed { r.modified.push("a.py".into()); }
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(print_sync_result(&r, &ASCII_GLYPHS, &mut out, &mut err).unwrap_err().to_string(), "resolution failed");
        assert!(out.is_empty());
        assert_eq!(String::from_utf8(err).unwrap(), "[!] owner warning\n");
    }
}

#[test]
fn cancellation_or_an_unspecified_failure_stays_a_failure() {
    for (cancelled, message) in [(true, "Sync cancelled"), (false, "Sync failed")] {
        let mut r = result(); r.success = false; r.cancelled = cancelled;
        let mut out = Vec::new();
        assert_eq!(print_sync_result(&r, &ASCII_GLYPHS, &mut out, &mut Vec::new()).unwrap_err().to_string(), message);
        assert!(out.is_empty());
    }
}
