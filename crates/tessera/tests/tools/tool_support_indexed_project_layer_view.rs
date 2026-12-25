// codechi:test zit
use ::search::search::rank::SearchResult;
use ::shared::test_support::TempDir;
use ::shared::{Language, Node, NodeKind};
use ::store::location::database_path;
use ::store::{LayeredStore, Store};
use ::tool_explore::explore::context::{find_relevant_context, FindRelevantContextOptions};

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
fn zit_a_plain_index_totals_read_error_answers_with_like_on_every_path() {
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
            Ok(vec!["a".to_string()]),
        ),
    ];
    for (label, search, expected) in cases {
        let found = search(&project.open(), "alphaOne").map(|hits| hits.into_iter().map(|hit| hit.node.id).collect());
        assert_eq!(found, expected, "{label}");
    }
}

fn project_with_unreadable_totals(label: &str) -> TestProject {
    let rows = [named("a", "alphaOne"), named("b", "beta")];
    let files = [file_record("src/a.rs", Language::Rust, 2)];
    let project = TestProject::with_rows(label, &rows, &[], &files, true);
    rusqlite::Connection::open(database_path(project.root()))
        .unwrap()
        .execute("UPDATE search_lengths SET length = 'not a number'", [])
        .unwrap();
    project
}

#[test]
fn zit_explore_finds_context_with_unreadable_plain_index_totals() {
    let base = project_with_unreadable_totals("explore-unreadable-totals");
    let options = FindRelevantContextOptions {
        search_limit: 8,
        traversal_depth: 3,
        max_nodes: 200,
        min_score: 0.2,
        node_kinds: Some(vec![NodeKind::Function]),
        ..Default::default()
    };
    let found = find_relevant_context(&base.open(), "alphaOne", &options)
        .map(|context| context.subgraph.nodes().iter().any(|node| node.id == "a"));
    assert_eq!(found, Ok(true), "explore context");
}

macro_rules! fuzzy_unreadable_totals_cases {
    ($(($test:ident, $overlay:expr, $method:ident)),+ $(,)?) => {
        $(
            #[test]
            fn $test() {
                let base = project_with_unreadable_totals(stringify!($test));
                let overlay = TempDir::new(stringify!($test));
                let project = if $overlay {
                    let db = database_path(base.root());
                    drop(LayeredStore::create(
                        &database_path(&overlay.path),
                        Box::new(Store::open_reader(&db).unwrap()),
                    ).unwrap());
                    IndexedProject::open_overlay(&overlay.path, &[base.root().to_path_buf()]).unwrap()
                } else {
                    base.open()
                };
                let found = project.$method("alphaOme", &[], 10)
                    .map(|hits| hits.into_iter().map(|hit| hit.node.id).collect::<Vec<_>>());
                assert_eq!(found, Ok(vec!["a".to_string()]), "{}", stringify!($test));
            }
        )+
    };
}

fuzzy_unreadable_totals_cases!(
    (zit_plain_unreadable_totals_search_nodes_uses_fuzzy, false, search_nodes),
    (zit_plain_unreadable_totals_context_search_nodes_uses_fuzzy, false, context_search_nodes),
    (zit_overlay_unreadable_totals_search_nodes_uses_fuzzy, true, search_nodes),
    (zit_overlay_unreadable_totals_context_search_nodes_uses_fuzzy, true, context_search_nodes),
);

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
