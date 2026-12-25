// codechi:test zit
use ::search::search::rank::SearchResult;
use ::shared::test_support::TempDir;
use ::shared::{Language, Node, NodeKind};
use ::store::location::database_path;
use ::store::{LayeredStore, Store};

use ::tool_support::project::test_project::{file_record, node, TestProject};
use ::tool_support::project::IndexedProject;

type Search = fn(&IndexedProject, &str) -> Result<Vec<SearchResult>, String>;

fn named(id: &str, name: &str) -> Node {
    Node {
        name: name.into(),
        qualified_name: name.into(),
        ..node(id, NodeKind::Function, "src/a.rs", Language::Rust)
    }
}

#[test]
fn zit_a_totals_read_error_takes_the_text_search_failure_path() {
    let rows = [named("a", "alphaOne"), named("b", "beta")];
    let files = [file_record("src/a.rs", Language::Rust, 2)];
    let project = TestProject::with_rows("layer-view-totals-error", &rows, &[], &files, true);
    rusqlite::Connection::open(database_path(project.root()))
        .unwrap()
        .execute("UPDATE search_lengths SET length = 'not a number'", [])
        .unwrap();
    let cases: [(&str, Search, Result<Vec<String>, String>); 2] = [
        ("search_nodes", |p, query| p.search_nodes(query, &[], 10), Ok(vec!["a".to_string()])),
        (
            "context_search_nodes",
            |p, query| p.context_search_nodes(query, &[], 10),
            Err("context search: full-text search failed for \"alphaOne\"".to_string()),
        ),
    ];
    for (label, search, expected) in cases {
        let found = search(&project.open(), "alphaOne").map(|hits| hits.into_iter().map(|hit| hit.node.id).collect());
        assert_eq!(found, expected, "{label}");
    }
}

#[test]
fn zit_an_overlay_totals_read_error_keeps_like_and_is_read_again_once_it_clears() {
    let rows = [named("a", "alphaOne"), named("b", "beta")];
    let files = [file_record("src/a.rs", Language::Rust, 2)];
    let base = TestProject::with_rows("layer-view-overlay-totals-error", &rows, &[], &files, true);
    let db = database_path(base.root());
    rusqlite::Connection::open(&db)
        .unwrap()
        .execute("UPDATE search_lengths SET length = 'not a number'", [])
        .unwrap();
    let overlay = TempDir::new("layer-view-overlay-totals-error-top");
    drop(LayeredStore::create(&database_path(&overlay.path), Box::new(Store::open_reader(&db).unwrap())).unwrap());
    let project = IndexedProject::open_overlay(&overlay.path, &[base.root().to_path_buf()]).unwrap();
    let cases: [(&str, Search); 2] = [
        ("search_nodes", |p, query| p.search_nodes(query, &[], 10)),
        ("context_search_nodes", |p, query| p.context_search_nodes(query, &[], 10)),
    ];
    for (label, search) in cases {
        let found = search(&project, "alphaOne").map(|hits| hits.into_iter().map(|hit| hit.node.id).collect::<Vec<_>>());
        assert_eq!(found, Ok(vec!["a".to_string()]), "{label}");
    }
    rusqlite::Connection::open(&db)
        .unwrap()
        .execute("UPDATE search_lengths SET length = 3", [])
        .unwrap();
    let fresh = IndexedProject::open_overlay(&overlay.path, &[base.root().to_path_buf()]).unwrap();
    for (label, search) in cases {
        let found = search(&project, "alphaOne beta").unwrap();
        let mut ids: Vec<&str> = found.iter().map(|hit| hit.node.id.as_str()).collect();
        ids.sort_unstable();
        assert_eq!(ids, ["a", "b"], "{label} once the error clears");
        assert_eq!(found, search(&fresh, "alphaOne beta").unwrap(), "{label} against a fresh open");
    }
}
