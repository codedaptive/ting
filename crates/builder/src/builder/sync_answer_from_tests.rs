// codechi:test rit
use super::{BuildAnswer, SyncAnswer};
use ::index::{new_index_result, IndexResult, ResolutionOutcome, SyncResult};

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_string()).collect()
}

/// A sync's re-extraction of `files` files, `nodes` nodes written, resolution as given, `total_ms` long.
fn extraction(files: usize, nodes: usize, resolution: ResolutionOutcome, total_ms: f64) -> IndexResult {
    let mut result = new_index_result(files, 0.25);
    result.success = true;
    result.files_indexed = files;
    result.nodes_created = nodes;
    result.resolution = resolution;
    result.timings.total_ms = total_ms;
    result
}

/// A build answer for `extraction`'s fields, written out by hand.
fn build_answer(files: usize, nodes: usize, resolution_error: Option<&str>, total_ms: f64) -> BuildAnswer {
    BuildAnswer {
        success: true,
        cancelled: false,
        files_discovered: files,
        files_indexed: files,
        files_unsupported: 0,
        files_skipped: 0,
        files_errored: 0,
        nodes_created: nodes,
        edges_created: 0,
        references_stored: 0,
        errors: Vec::new(),
        resolution_error: resolution_error.map(str::to_string),
        total_ms,
        warnings: Vec::new(),
    }
}

#[test]
fn a_sync_result_maps_field_for_field_with_its_extraction_as_a_build_answer() {
    let changed = SyncResult {
        success: false,
        cancelled: true,
        files_checked: 7,
        added: strings(&["src/b.rs"]),
        modified: strings(&["src/a.rs", "src/c.rs"]),
        removed: strings(&["src/d.rs"]),
        unchanged: 3,
        failed: strings(&["src/e.rs"]),
        not_read: strings(&["src/unread.rs", "src/also-unread.rs"]),
        nodes_removed: 4,
        edges_reattached: 2,
        references_resurrected: 1,
        extraction: extraction(3, 11, ResolutionOutcome::Failed { error: "disk full".into() }, 8.0),
        warnings: strings(&["search sidecar: commit failed"]),
    };
    let nothing = SyncResult {
        success: true,
        cancelled: false,
        files_checked: 2,
        added: Vec::new(),
        modified: Vec::new(),
        removed: Vec::new(),
        unchanged: 2,
        failed: Vec::new(),
        not_read: Vec::new(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: extraction(0, 0, ResolutionOutcome::NotRun { reason: "nothing changed".into() }, 0.5),
        warnings: Vec::new(),
    };
    let rows = [
        (
            "changed",
            changed,
            SyncAnswer {
                success: false,
                cancelled: true,
                files_checked: 7,
                added: strings(&["src/b.rs"]),
                modified: strings(&["src/a.rs", "src/c.rs"]),
                removed: strings(&["src/d.rs"]),
                unchanged: 3,
                failed: strings(&["src/e.rs"]),
                not_read: strings(&["src/unread.rs", "src/also-unread.rs"]),
                nodes_removed: 4,
                edges_reattached: 2,
                references_resurrected: 1,
                extraction: build_answer(3, 11, Some("disk full"), 8.0),
                warnings: strings(&["search sidecar: commit failed"]),
            },
            serde_json::json!(["src/unread.rs", "src/also-unread.rs"]),
        ),
        (
            "nothing changed",
            nothing,
            SyncAnswer {
                success: true,
                cancelled: false,
                files_checked: 2,
                added: Vec::new(),
                modified: Vec::new(),
                removed: Vec::new(),
                unchanged: 2,
                failed: Vec::new(),
                not_read: Vec::new(),
                nodes_removed: 0,
                edges_reattached: 0,
                references_resurrected: 0,
                extraction: build_answer(0, 0, None, 0.5),
                warnings: Vec::new(),
            },
            serde_json::json!([]),
        ),
    ];
    for (name, result, answer, not_read_json) in rows {
        let actual = SyncAnswer::from(&result);
        assert_eq!(actual, answer, "{name}");
        assert_eq!(serde_json::to_value(&actual).unwrap()["notRead"], not_read_json, "{name}");
    }
}
