// codechi:test zit
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use ::search::search::corpus::SearchWriter;
use ::shared::{Language, NodeKind};
use ::store::location::database_path;
use ::store::{StateRead, Store, StoreBatch};

use super::super::indexed_project_layer_view::own_search_brackets;
use super::super::test_project::{file_record, node, TestProject};

#[test]
fn zit_a_search_inside_read_state_opens_no_bracket_of_its_own_and_a_commit_sends_the_outer_round_again() {
    let rows = [node("alpha", NodeKind::Function, "src/a.rs", Language::Rust)];
    let files = [file_record("src/a.rs", Language::Rust, 1)];
    let fixture = TestProject::with_rows("search-outer-bracket", &rows, &[], &files, true);
    let project = fixture.open();
    let db = database_path(fixture.root());
    let written = Arc::new(AtomicBool::new(false));
    let once = Arc::clone(&written);
    project.set_read_probe(Arc::new(move |_: &Store| {
        if !once.swap(true, Ordering::SeqCst) {
            let nodes = [node("gamma", NodeKind::Function, "src/c.rs", Language::Rust)];
            let files = [file_record("src/c.rs", Language::Rust, 1)];
            let batch = StoreBatch { nodes: &nodes, files: &files, ..StoreBatch::default() };
            let writer = Store::open_writer(&db).unwrap();
            writer.replace_file_rows(&["src/c.rs"], &batch).unwrap();
            let revision = writer.content_revision().unwrap();
            writer.close().unwrap();
            SearchWriter::open(&db).unwrap().stamp_content_revision(revision).unwrap();
        }
    }));
    let rounds = Cell::new(0);
    let before = own_search_brackets();
    let outcome = project.read_state(|p| {
        rounds.set(rounds.get() + 1);
        Ok(p.search_nodes("gamma", &[], 10))
    }).unwrap();
    assert_eq!(own_search_brackets(), before);
    assert!(written.load(Ordering::SeqCst));
    assert_eq!(rounds.get(), 2);
    let StateRead::Read { value, .. } = outcome else { panic!("state did not settle") };
    let ids: Vec<_> = value.unwrap().into_iter().map(|hit| hit.node.id).collect();
    assert_eq!(ids, ["gamma"]);
}

#[test]
fn zit_a_search_outside_any_bracket_opens_its_own_bracket() {
    let rows = [node("alpha", NodeKind::Function, "src/a.rs", Language::Rust)];
    let files = [file_record("src/a.rs", Language::Rust, 1)];
    let fixture = TestProject::with_rows("search-own-bracket", &rows, &[], &files, true);
    let project = fixture.open();
    let before = own_search_brackets();
    let ids: Vec<_> = project.search_nodes("alpha", &[], 10).unwrap()
        .into_iter().map(|hit| hit.node.id).collect();
    assert_eq!(own_search_brackets(), before + 1);
    assert_eq!(ids, ["alpha"]);
}
