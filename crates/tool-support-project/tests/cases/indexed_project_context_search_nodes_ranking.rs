use search_api::ContextRead;
use search_api::SearchRead;
use super::*;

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
            ..node("helper", NodeKind::Function, "optional-skills/scripts/helper.rs", Language::Rust)
        },
    ];
    TestProject::with_rows(label, &rows, &[], &[], true)
}

/// Write `ccting.json` as `body` under `root`, its mtime set to `secs` after the epoch, so the reload is seen
/// without a sleep.
fn write_config(root: &Path, body: &str, secs: u64) {
    let path = root.join(::source_data::PROJECT_CONFIG_FILENAME);
    std::fs::write(&path, body).unwrap();
    let file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
    let mtime = SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
    file.set_times(std::fs::FileTimes::new().set_modified(mtime)).unwrap();
}

fn score_of(hits: &[SearchResult], id: &str) -> f64 {
    hits.iter().find(|hit| hit.node.id == id).unwrap_or_else(|| panic!("{id} is not a hit")).score
}

#[test]
fn deprioritize_config_context_search_nodes_damps_the_same_as_search_nodes() {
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
fn deprioritize_config_context_search_nodes_keeps_the_full_text_error_with_the_config() {
    let dir = fixture("context-search-deprioritize-error", true);
    write_config(dir.root(), r#"{"deprioritize": ["src/"]}"#, 1_900_000_201);
    let strict = dir.open();
    let db = database_path(dir.root());
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.discard(&db).unwrap();
    let reason = strict.context_search_nodes("alpha", &[], 10).unwrap_err();
    assert!(reason.contains("full-text"), "{reason}");
}
