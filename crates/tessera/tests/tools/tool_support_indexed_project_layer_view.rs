// codechi:test zit
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use ::search::search::corpus::SearchWriter;
use ::search::search::rank::SearchResult;
use ::shared::test_support::TempDir;
use ::shared::{Language, Node, NodeKind};
use ::store::location::database_path;
use ::store::{FileWrites, LayeredStore, Store, StoreBatch};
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
    let project = project_with_unreadable_totals("layer-view-totals-error");
    let cases: [(&str, Search, Result<Vec<String>, String>); 2] = [
        ("search_nodes", |p, query| p.search_nodes(query, &[], 10), Ok(vec!["a".to_string()])),
        (
            "context_search_nodes",
            |p, query| p.context_search_nodes(query, &[], 10),
            Ok(vec!["a".to_string()]),
        ),
    ];
    for (label, search, expected) in cases {
        let found = search(&project.open(), "alpha").map(|hits| hits.into_iter().map(|hit| hit.node.id).collect());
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

fn overlay_with_unreadable_totals(label: &str) -> (TestProject, TempDir, IndexedProject) {
    let base = project_with_unreadable_totals(label);
    let overlay = TempDir::new(label);
    let bottom = Store::open_reader(&database_path(base.root())).unwrap();
    drop(LayeredStore::create(&database_path(&overlay.path), Box::new(bottom)).unwrap());
    let project = IndexedProject::open_overlay(&overlay.path, &[base.root().to_path_buf()]).unwrap();
    (base, overlay, project)
}

fn explore_finds_alpha_one(project: &IndexedProject) -> Result<bool, String> {
    let options = FindRelevantContextOptions {
        search_limit: 8,
        traversal_depth: 3,
        max_nodes: 200,
        min_score: 0.2,
        node_kinds: Some(vec![NodeKind::Function]),
        ..Default::default()
    };
    find_relevant_context(project, "alphaOne", &options)
        .map(|context| context.subgraph.nodes().iter().any(|node| node.id == "a"))
}

#[test]
fn zit_explore_finds_context_with_unreadable_plain_index_totals() {
    let base = project_with_unreadable_totals("explore-unreadable-totals");
    assert_eq!(explore_finds_alpha_one(&base.open()), Ok(true), "explore context");
}

#[test]
fn zit_explore_finds_context_through_an_overlay_with_unreadable_totals() {
    let (_base, _overlay, project) = overlay_with_unreadable_totals("explore-overlay-unreadable-totals");
    assert_eq!(explore_finds_alpha_one(&project), Ok(true), "explore context through the overlay");
}

macro_rules! fuzzy_unreadable_totals_cases {
    ($(($test:ident, $overlay:expr, $method:ident)),+ $(,)?) => {
        $(
            #[test]
            fn $test() {
                let (_base, _overlay, project) = if $overlay {
                    let (base, overlay, project) = overlay_with_unreadable_totals(stringify!($test));
                    (base, Some(overlay), project)
                } else {
                    let base = project_with_unreadable_totals(stringify!($test));
                    let project = base.open();
                    (base, None, project)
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
    let (base, overlay, project) = overlay_with_unreadable_totals("layer-view-overlay-totals-error");
    let cases: [(&str, Search); 2] = [
        ("search_nodes", |p, query| p.search_nodes(query, &[], 10)),
        ("context_search_nodes", |p, query| p.context_search_nodes(query, &[], 10)),
    ];
    for (label, search) in cases {
        let found = search(&project, "alphaOne").map(|hits| hits.into_iter().map(|hit| hit.node.id).collect::<Vec<_>>());
        assert_eq!(found, Ok(vec!["a".to_string()]), "{label}");
    }
    rusqlite::Connection::open(database_path(base.root()))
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

fn add_a_file(base: &Path, overlay: Option<&Path>) {
    let nodes = [Node { file_path: "src/c.rs".into(), ..named("c", "gamma") }];
    let files = [file_record("src/c.rs", Language::Rust, 1)];
    let batch = StoreBatch { nodes: &nodes, files: &files, ..StoreBatch::default() };
    let db = database_path(base);
    if let Some(overlay) = overlay {
        let bottom = Store::open_reader(&db).unwrap();
        let layer = LayeredStore::open(&database_path(overlay), Box::new(bottom)).unwrap();
        layer.replace_file_rows(&["src/c.rs"], &batch).unwrap();
        return;
    }
    let writer = Store::open_writer(&db).unwrap();
    writer.replace_file_rows(&["src/c.rs"], &batch).unwrap();
    let revision = writer.content_revision().unwrap();
    writer.close().unwrap();
    SearchWriter::open(&db).unwrap().stamp_content_revision(revision).unwrap();
}

#[test]
fn zit_a_write_between_the_totals_and_the_nodes_is_answered_from_one_state() {
    let search_nodes: Search = |p, query| p.search_nodes(query, &[], 10);
    let context_search_nodes: Search = |p, query| p.context_search_nodes(query, &[], 10);
    let cases = [
        ("plain search_nodes", false, search_nodes),
        ("plain context_search_nodes", false, context_search_nodes),
        ("overlay search_nodes", true, search_nodes),
        ("overlay context_search_nodes", true, context_search_nodes),
    ];
    let mut mixed = Vec::new();
    for (label, layered, search) in cases {
        let rows = [named("a", "alphaOne"), named("b", "beta")];
        let files = [file_record("src/a.rs", Language::Rust, 2)];
        let base = TestProject::with_rows("layer-view-one-state", &rows, &[], &files, true);
        let top = TempDir::new("layer-view-one-state-top");
        if layered {
            let bottom = Store::open_reader(&database_path(base.root())).unwrap();
            drop(LayeredStore::create(&database_path(&top.path), Box::new(bottom)).unwrap());
        }
        let open = || {
            if layered {
                IndexedProject::open_overlay(&top.path, &[base.root().to_path_buf()]).unwrap()
            } else {
                base.open()
            }
        };
        let project = open();
        let before = search(&project, "alphaOne").unwrap();
        let written = Arc::new(AtomicBool::new(false));
        let (once, base_root) = (Arc::clone(&written), base.root().to_path_buf());
        let overlay_root = layered.then(|| top.path.clone());
        project.set_read_probe(Arc::new(move |_: &Store| {
            if !once.swap(true, Ordering::SeqCst) {
                add_a_file(&base_root, overlay_root.as_deref());
            }
        }));
        let found = search(&project, "alphaOne").unwrap();
        assert!(written.load(Ordering::SeqCst), "{label}: the probe wrote");
        let after = search(&open(), "alphaOne").unwrap();
        assert_ne!(before, after, "{label}: the write changes the answer");
        if found != after {
            mixed.push((label, found, after));
        }
    }
    assert!(mixed.is_empty(), "(row, found, answer after the write): {mixed:?}");
}
