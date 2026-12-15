use cli_index_report::render_status_text;
use cli_index_report::StatusFacts;
use cli_support_terminal::{Glyphs, PLAIN_COLORS, UNICODE_GLYPHS};
use repo_state_freshness::PendingChangeCounts;
use shared::PROGRAM_NAME;
use graph_data::{IndexCompletion, LayerId, LayerState};

/// The state of the layer whose database is `db`, recording `revision`, after `writes` writes.
pub(super) fn layer(db: &str, revision: Option<&str>, writes: u64) -> LayerState {
    LayerState {
        layer: LayerId::new(db),
        recorded_revision: revision.map(str::to_string),
        writes,
        completion: IndexCompletion::Complete,
    }
}

pub(super) fn facts() -> StatusFacts {
    StatusFacts {
        project_path: "/repo".into(), index_path: "/repo/.ccting".into(),
        files: 2, nodes: 3, edges: 4, pending_refs: 0,
        db_bytes: 1_048_576, wal_bytes: 0, wal_heal_threshold: 2_097_152,
        last_indexed_ms: None,
        nodes_by_kind: vec![("function".into(), 3)],
        files_by_language: vec![("rust".into(), 2)],
        changes: PendingChangeCounts::default(), search_sidecar: true,
        rebuild_in_progress: false, mismatch: None, current_extraction_version: 28,
        version: "1.6.2".into(),
        layer_states: vec![layer("/repo/.ccting/ccting.db", Some("abc"), 4)],
        ..Default::default()
    }
}

fn render(f: &StatusFacts) -> String {
    let mut out = Vec::new();
    let g = Glyphs { colors: PLAIN_COLORS, ..UNICODE_GLYPHS };
    render_status_text(f, &g, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn wal_size_is_omitted_at_zero_and_warns_only_past_both_thresholds() {
    let mut f = facts();
    for (db, threshold, wal, warns) in [
        (4_194_304, 2_097_152, 4_194_304, false),
        (4_194_304, 2_097_152, 4_194_305, true),
        (1_048_576, 2_097_152, 2_097_152, false),
        (1_048_576, 2_097_152, 2_097_153, true),
    ] {
        f.db_bytes = db; f.wal_heal_threshold = threshold; f.wal_bytes = wal;
        let out = render(&f);
        assert!(out.contains("  WAL Size:  "), "{out}");
        assert_eq!(out.contains(&format!("⚠ The write-ahead log is larger than the database — killed sessions left it behind. The next \"{PROGRAM_NAME} sync\" reclaims it; if it persists after that, another live Ting process is holding it.\n")), warns, "{out}");
    }
    assert!(!render(&facts()).contains("WAL Size:"));
}

#[test]
fn rit_rebuild_suppresses_wal_and_pending_reference_warnings_and_stops_after_languages() {
    let mut f = facts();
    f.rebuild_in_progress = true; f.pending_refs = 12; f.wal_bytes = 3_145_728;
    f.changes.added = 3;
    let out = render(&f);
    assert!(out.contains(&format!("⚠ An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — the statistics below are a snapshot of it.\n")));
    assert!(out.contains("  WAL Size:  3.00 MB\n"));
    assert!(!out.contains("write-ahead log is larger"));
    assert!(!out.contains("references from an interrupted run"));
    assert!(out.ends_with("Files by Language:\n  rust            2\n\nIndex: abc write 4\n"), "{out}");
    assert!(!out.contains("Pending Changes:"));
    assert!(!out.contains("Index is up to date"));
}

#[test]
fn pending_references_at_rest_are_reported() {
    let mut f = facts(); f.pending_refs = 1234;
    assert!(render(&f).contains(&format!("⚠ 1,234 references from an interrupted run are awaiting resolution — some callers/impact edges are missing. Run \"{PROGRAM_NAME} sync\" to resolve them.\n")));
}

#[test]
fn pending_counts_determine_sync_advice_before_the_index_lines() {
    let mut f = facts(); f.changes = PendingChangeCounts { added: 1234, modified: 0, removed: 2 };
    let out = render(&f);
    assert!(out.ends_with(&format!("Pending Changes:\n  Added:     1234 files\n  Removed:   2 files\nℹ Run \"{PROGRAM_NAME} sync\" to update the index\n\nIndex: abc write 4\n")), "{out}");
    assert!(!out.contains("Modified:"));
    assert!(!out.contains("Index is up to date"));
    for (name, states, end) in [
        ("one layer", vec![layer("/repo/.ccting/ccting.db", Some("abc"), 4)], "\n\nIndex: abc write 4\n"),
        (
            "two layers, top first",
            vec![layer("/wt/.ccting/ccting.db", Some("def"), 2), layer("/repo/.ccting/ccting.db", Some("abc"), 7)],
            "\n\nIndex: def write 2\nIndex: abc write 7\n",
        ),
        ("empty revision", vec![layer("/repo/.ccting/ccting.db", Some(""), 0)], "\n\nIndex: no revision write 0\n"),
        ("no revision", vec![layer("/repo/.ccting/ccting.db", None, 3)], "\n\nIndex: no revision write 3\n"),
    ] {
        let mut f = facts();
        f.layer_states = states;
        let out = render(&f);
        assert!(out.ends_with(&format!("✓ Index is up to date{end}")), "{name}: {out}");
    }
}

#[path = "status_details.rs"]
mod status_details;
