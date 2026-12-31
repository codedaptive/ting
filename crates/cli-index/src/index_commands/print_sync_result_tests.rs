// codechi:test rit
use super::print_sync_result;
use ::builder::{BuildAnswer, SyncAnswer};
use ::cli_support::ASCII_GLYPHS;

fn result() -> SyncAnswer {
    SyncAnswer { success: true, cancelled: false, files_checked: 0, added: vec![], modified: vec![],
        removed: vec![], unchanged: 0, failed: vec![], not_read: vec![], nodes_removed: 0, edges_reattached: 0,
        references_resurrected: 0, warnings: vec!["owner warning".into()],
        extraction: BuildAnswer { success: true, cancelled: false, files_discovered: 0, files_indexed: 0,
            files_unsupported: 0, files_skipped: 0, files_errored: 0, nodes_created: 0, edges_created: 0,
            references_stored: 0, errors: vec![], resolution_error: None, total_ms: 0.0, warnings: vec![] } }
}

#[test]
fn unchanged_and_changed_successes_keep_the_pinned_text_and_owner_warnings() {
    let rows: [(&str, bool, &[&str], &str); 4] = [
        ("unchanged", false, &[], "[i] Already up to date\nDone\n"),
        ("changed", true, &[],
            "[OK] Synced 3 changed files\n[i] Added: 1, Modified: 1, Removed: 1 - 1,234 nodes in 1.5s\nDone\n"),
        ("not read", false, &["d.py", "e.py"], "[!] Not read: d.py, e.py\nDone\n"),
        ("changed and not read", true, &["d.py"],
            "[OK] Synced 3 changed files\n[i] Added: 1, Modified: 1, Removed: 1 - 1,234 nodes in 1.5s\n[!] Not read: d.py\nDone\n"),
    ];
    for (name, changed, not_read, stdout) in rows {
        let mut r = result();
        if changed {
            r.added.push("a.py".into()); r.modified.push("b.py".into()); r.removed.push("c.py".into());
            r.extraction.nodes_created = 1234; r.extraction.total_ms = 1500.0;
        }
        r.not_read = not_read.iter().map(|f| (*f).into()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        print_sync_result(&r, &ASCII_GLYPHS, &mut out, &mut err).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), stdout, "{name}: stdout");
        assert_eq!(String::from_utf8(err).unwrap(), "[!] owner warning\n", "{name}: stderr");
    }
}

#[test]
fn unsuccessful_results_preserve_the_failure_and_never_print_a_success_summary() {
    for changed in [false, true] {
        let mut r = result(); r.success = false;
        r.extraction.resolution_error = Some("resolution failed".into());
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
