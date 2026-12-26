// codechi:test rit
use std::path::Path;
use std::time::{Duration, SystemTime};

use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::search::search::corpus::search_sidecar_path;
use ::search::search::corpus::SearchWriter;
use ::search::search::rank::SearchResult;
use ::store::location::database_path;

use super::indexed_project_deprioritized_paths_tests::deprioritized_loss;
use super::test_project::{file_record, node, TestProject};

fn named(id: &str, kind: NodeKind, name: &str) -> Node {
    Node {
        name: name.into(),
        qualified_name: name.into(),
        ..node(id, kind, "src/a.rs", Language::Rust)
    }
}

fn rows() -> Vec<Node> {
    vec![
        named("a", NodeKind::Function, "signInWithGoogle"),
        named("b", NodeKind::Method, "signIn"),
        Node {
            docstring: Some("draws the widget".into()),
            ..named("c", NodeKind::Function, "render")
        },
    ]
}

fn ids(project: &TestProject, query: &str, kinds: &[NodeKind]) -> Vec<String> {
    let hits = project.open().search_nodes(query, kinds, 10).unwrap();
    hits.into_iter().map(|hit| hit.node.id).collect()
}

#[test]
fn rit_the_search_ranks_the_exact_name_first_and_filters_by_kind() {
    let files = [file_record("src/a.rs", Language::Rust, 3)];
    let project = TestProject::with_rows("search-nodes", &rows(), &[], &files, true);
    assert_eq!(ids(&project, "signIn", &[]), ["b", "a"]);
    assert_eq!(ids(&project, "signIn", &[NodeKind::Function]), ["a"]);
    // The sidecar's full text reaches docstrings.
    assert_eq!(ids(&project, "widget", &[]), ["c"]);
}

#[test]
fn rit_without_a_readable_sidecar_the_search_still_answers_by_name() {
    let files = [file_record("src/a.rs", Language::Rust, 3)];
    let project = TestProject::with_rows("search-nodes-bad", &rows(), &[], &files, false);
    std::fs::write(
        search_sidecar_path(
            &project
                .root()
                .join(::store::location::DEFAULT_INDEX_DIR)
                .join(::store::location::DATABASE_FILENAME),
        ),
        b"not sqlite",
    )
    .unwrap();
    assert_eq!(ids(&project, "signIn", &[]), ["b", "a"]);
    assert!(ids(&project, "widget", &[]).is_empty());
}

/// Two functions named `usage`: the product's, and a helper under `optional-skills/`, the path the config names.
fn usage_project(label: &str) -> TestProject {
    let rows = [
        Node {
            file_path: "src/meter.rs".into(),
            ..named("product", NodeKind::Function, "usage")
        },
        Node {
            file_path: "optional-skills/usage/scripts/helper.rs".into(),
            ..named("helper", NodeKind::Function, "usage")
        },
    ];
    let files = [
        file_record("src/meter.rs", Language::Rust, 1),
        file_record("optional-skills/usage/scripts/helper.rs", Language::Rust, 1),
    ];
    TestProject::with_rows(label, &rows, &[], &files, true)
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
fn rit_deprioritize_config_search_nodes_damps_the_name_bonus_and_takes_the_path_penalty_once() {
    let project = usage_project("search-nodes-deprioritize");
    let open = project.open();
    let before = open.search_nodes("usage", &[], 10).unwrap();
    write_config(project.root(), r#"{"deprioritize": ["optional-skills/"]}"#, 1_900_000_100);
    let after = open.search_nodes("usage", &[], 10).unwrap();
    let loss = score_of(&before, "helper") - score_of(&after, "helper");
    assert!(
        (loss - deprioritized_loss("usage", "usage")).abs() < 1e-9,
        "helper lost {loss}, expected {}",
        deprioritized_loss("usage", "usage")
    );
    assert_eq!(score_of(&before, "product"), score_of(&after, "product"));
}

#[test]
fn rit_deprioritize_config_search_nodes_keeps_the_kind_filter_and_the_limit_over_the_damped_order() {
    let project = usage_project("search-nodes-deprioritize-kind");
    let open = project.open();
    assert!(open
        .search_nodes("usage", &[NodeKind::Class], 10)
        .unwrap()
        .is_empty());
    // Control: the helper's path names the query, so without the config it is the one hit a limit of 1 keeps.
    let before = open.search_nodes("usage", &[NodeKind::Function], 1).unwrap();
    assert_eq!(before[0].node.id, "helper", "control");
    write_config(project.root(), r#"{"deprioritize": ["optional-skills/"]}"#, 1_900_000_101);
    let after = open.search_nodes("usage", &[NodeKind::Function], 1).unwrap();
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].node.id, "product");
}

fn fallback_project(label: &str) -> TestProject {
    TestProject::with_rows(
        label,
        &[
            node("AlphaService", NodeKind::Class, "src/a.rs", Language::Rust),
            node("alphaCall", NodeKind::Function, "src/b.rs", Language::Rust),
        ],
        &[],
        &[],
        true,
    )
}

macro_rules! sidecar_read_error_cases {
    ($(($test:ident, $deprioritize:expr)),+ $(,)?) => {
        $(
            #[test]
            fn $test() {
                let dir = fallback_project(stringify!($test));
                if $deprioritize {
                    write_config(dir.root(), r#"{"deprioritize": ["src/"]}"#, 1_900_000_201);
                }
                let project = dir.open();
                rusqlite::Connection::open(search_sidecar_path(&database_path(dir.root())))
                    .unwrap()
                    .execute("DROP TABLE search_meta", [])
                    .unwrap();
                let found = project.search_nodes("alpha", &[], 10);
                assert!(found.is_ok(), "{}: {found:?}", stringify!($test));
                let found = found.unwrap();
                let mut ids: Vec<_> = found.iter().map(|hit| hit.node.id.as_str()).collect();
                ids.sort_unstable();
                assert_eq!(ids, ["AlphaService", "alphaCall"]);
            }
        )+
    };
}

sidecar_read_error_cases!(
    (rit_sidecar_read_error_uses_like, false),
    (rit_sidecar_read_error_with_deprioritize_uses_like, true),
);

#[test]
fn rit_a_discarded_sidecar_reader_is_dropped_and_search_falls_back() {
    let dir = fallback_project("search-nodes-refresh-error");
    let strict = dir.open();
    let legacy = dir.open();
    let db = database_path(dir.root());
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.discard(&db).unwrap();
    assert!(!strict.search_nodes("alpha", &[], 10).unwrap().is_empty());
    assert!(strict.search().unwrap().is_none());
    assert!(!legacy.search_nodes("alpha", &[], 10).unwrap().is_empty());
}
