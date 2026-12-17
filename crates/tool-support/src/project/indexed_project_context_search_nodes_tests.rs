// codechi:test rit
use std::path::Path;
use std::time::{Duration, SystemTime};

use super::indexed_project_deprioritized_paths_tests::deprioritized_loss;
use super::test_project::{node, TestProject};
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::store::location::database_path;
use ::search::search::corpus::search_sidecar_path;
use ::search::search::corpus::SearchWriter;
use ::search::search::rank::SearchResult;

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
fn rit_healthy_and_absent_sidecars_keep_the_existing_search_order_scores_and_filters() {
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
fn rit_unreadable_sidecar_open_errors_are_returned_without_like_fallback() {
    let dir = fixture("context-search-open-error", false);
    let project = dir.open();
    std::fs::write(
        search_sidecar_path(&database_path(dir.root())),
        b"not a SQLite database",
    )
    .unwrap();
    assert!(project.context_search_nodes("alpha", &[], 10).is_err());
    assert!(!project.search_nodes("alpha", &[], 10).unwrap().is_empty());
}

#[test]
fn rit_a_failed_reader_is_reported_and_released_without_changing_legacy_fallback() {
    let dir = fixture("context-search-refresh-error", true);
    let strict = dir.open();
    let legacy = dir.open();
    let db = database_path(dir.root());
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.discard(&db).unwrap();
    let reason = strict.context_search_nodes("alpha", &[], 10).unwrap_err();
    assert!(reason.contains("full-text"), "{reason}");
    assert!(strict.search().unwrap().is_none());
    assert!(!legacy.search_nodes("alpha", &[], 10).unwrap().is_empty());
    assert!(!strict.context_search_nodes("alpha", &[], 10).unwrap().is_empty());
}

#[test]
fn rit_a_sidecar_read_failure_cannot_be_hidden_by_a_successful_like_match() {
    let dir = fixture("context-search-sidecar-read-error", true);
    let project = dir.open();
    let connection = rusqlite::Connection::open(
        search_sidecar_path(&database_path(dir.root())),
    )
    .unwrap();
    // Every reader call reads search_meta first (its generation check), so this breaks the sidecar read.
    connection.execute("DROP TABLE search_meta", []).unwrap();
    let reason = project.context_search_nodes("alpha", &[], 10).unwrap_err();
    assert!(reason.contains("full-text"), "{reason}");
}

/// Two functions named `usage`: the product's, and a helper under `optional-skills/`, the path the config names.
fn usage_project(label: &str) -> TestProject {
    let rows = [
        Node {
            name: "usage".into(),
            qualified_name: "usage".into(),
            ..node("product", NodeKind::Function, "src/meter.rs", Language::Rust)
        },
        Node {
            name: "usage".into(),
            qualified_name: "usage".into(),
            ..node(
                "helper",
                NodeKind::Function,
                "optional-skills/scripts/helper.rs",
                Language::Rust,
            )
        },
    ];
    TestProject::with_rows(label, &rows, &[], &[], true)
}

/// Write `ccting.json` as `body` under `root`, its mtime set to `secs` after the epoch, so the reload is seen
/// without a sleep.
fn write_config(root: &Path, body: &str, secs: u64) {
    let path = root.join(::source_files::PROJECT_CONFIG_FILENAME);
    std::fs::write(&path, body).unwrap();
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .unwrap();
    let mtime = SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
    file.set_times(std::fs::FileTimes::new().set_modified(mtime))
        .unwrap();
}

fn score_of(hits: &[SearchResult], id: &str) -> f64 {
    hits.iter()
        .find(|hit| hit.node.id == id)
        .unwrap_or_else(|| panic!("{id} is not a hit"))
        .score
}

#[test]
fn rit_deprioritize_config_context_search_nodes_damps_the_same_as_search_nodes() {
    let project = usage_project("context-search-deprioritize");
    let open = project.open();
    let before = open.context_search_nodes("usage", &[], 10).unwrap();
    write_config(project.root(), r#"{"deprioritize": ["optional-skills/"]}"#, 1_900_000_200);
    let after = open.context_search_nodes("usage", &[], 10).unwrap();
    let loss = score_of(&before, "helper") - score_of(&after, "helper");
    assert!(
        (loss - deprioritized_loss("usage", "usage")).abs() < 1e-9,
        "helper lost {loss}, expected {}",
        deprioritized_loss("usage", "usage")
    );
    assert_eq!(score_of(&before, "product"), score_of(&after, "product"));
    assert_eq!(after, open.search_nodes("usage", &[], 10).unwrap());
}

#[test]
fn rit_deprioritize_config_context_search_nodes_keeps_the_full_text_error_with_the_config() {
    let dir = fixture("context-search-deprioritize-error", true);
    write_config(dir.root(), r#"{"deprioritize": ["src/"]}"#, 1_900_000_201);
    let strict = dir.open();
    let db = database_path(dir.root());
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.discard(&db).unwrap();
    let reason = strict.context_search_nodes("alpha", &[], 10).unwrap_err();
    assert!(reason.contains("full-text"), "{reason}");
}
