use search_api::ContextRead;
use search_api::SearchRead;
use search_api::SearchResult;
use std::path::Path;
use std::time::{Duration, SystemTime};

use crate::indexed_project_deprioritized_paths::deprioritized_loss;
use crate::test_project::{node, TestProject};
use search_sidecar::search_sidecar_path;
use search_writer::SearchWriter;
use shared_model::{Language, Node, NodeKind};
use store_location::database_path;

fn fixture(label: &str, sidecar: bool) -> TestProject {
    TestProject::with_rows(
        label,
        &[
            node("AlphaService", NodeKind::Class, "src/a.rs", Language::Rust),
            node("alphaCall", NodeKind::Function, "src/b.rs", Language::Rust),
        ],
        &[],
        &[],
        sidecar,
    )
}

#[test]
fn healthy_and_absent_sidecars_keep_the_existing_search_order_scores_and_filters() {
    for sidecar in [false, true] {
        let dir = fixture("context-search-order", sidecar);
        let project = dir.open();
        for query in ["alpha", "AlphaService", "zzmissing"] {
            for kinds in [vec![], vec![NodeKind::Class]] {
                assert_eq!(
                    project.context_search_nodes(query, &kinds, 10).unwrap(),
                    project.search_nodes(query, &kinds, 10).unwrap(),
                    "{query}, sidecar={sidecar}"
                );
            }
        }
    }
}

#[test]
fn unreadable_sidecar_open_errors_are_returned_without_like_fallback() {
    let dir = fixture("context-search-open-error", false);
    let project = dir.open();
    std::fs::write(search_sidecar_path(&database_path(dir.root())), b"not a SQLite database").unwrap();
    assert!(project.context_search_nodes("alpha", &[], 10).is_err());
    assert!(!project.search_nodes("alpha", &[], 10).unwrap().is_empty());
}

#[test]
fn a_failed_reader_is_reported_and_released_without_changing_legacy_fallback() {
    let dir = fixture("context-search-refresh-error", true);
    let strict = dir.open();
    let legacy = dir.open();
    let db = database_path(dir.root());
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.discard(&db).unwrap();
    let reason = strict.context_search_nodes("alpha", &[], 10).unwrap_err();
    assert!(reason.contains("full-text"), "{reason}");
    assert!(strict.sidecar().unwrap().is_none());
    assert!(!legacy.search_nodes("alpha", &[], 10).unwrap().is_empty());
    assert!(!strict.context_search_nodes("alpha", &[], 10).unwrap().is_empty());
}

#[test]
fn a_sidecar_read_failure_cannot_be_hidden_by_a_successful_like_match() {
    let dir = fixture("context-search-sidecar-read-error", true);
    let project = dir.open();
    let connection = rusqlite::Connection::open(search_sidecar_path(&database_path(dir.root()))).unwrap();
    // Every reader call reads search_meta first (its generation check), so this breaks the sidecar read.
    connection.execute("DROP TABLE search_meta", []).unwrap();
    let reason = project.context_search_nodes("alpha", &[], 10).unwrap_err();
    assert!(reason.contains("full-text"), "{reason}");
}

#[path = "indexed_project_context_search_nodes_ranking.rs"]
mod ranking;
