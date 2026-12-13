//! A sync gives the same synthesized edges as a cold build of the same tree (fork 4fdda779 src/index.ts:1240-1242,
//! 1723-1726 set `synthesis_pending` for a file that opens synthesis, and :1824-1836 rerun it after the sync). The
//! project: a Swift protocol whose extension's `draw` Circle overrides, which a cold build's synthesis turns into one
//! edge, Drawable.swift:6 -> Circle.swift:2. A sync then edits Circle.swift, the implementing file, and its
//! synthesized edges are compared with a fresh cold build of the edited tree, both ways: an edit that adds an
//! implementation (an edge the sync must add) and one that drops the conformance (an edge the sync must remove).
//! A sync that does not rerun synthesis keeps the old set. Joins a cold build (`index_repo`), a sync (`sync_repo`), the resolve lane's
//! synthesis and the store.

use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::store_handle::Store;

use crate::sync_rebind_support::{indexed, Rebind};

const DRAWABLE: &str = "protocol Drawable {\n    func draw()\n}\n\nextension Drawable {\n    func draw() {}\n}\n";
const CIRCLE: &str = "class Circle: Drawable {\n    func draw() {}\n}\n";

/// Each stored edge whose metadata has `synthesizedBy`, as `source file:line -> target file:line`, sorted.
fn synthesized(store: &Store) -> Vec<String> {
    let at = |id: &str| {
        store.node_by_id(id).unwrap().map_or_else(|| format!("?{id}"), |n| format!("{}:{}", n.file_path, n.start_line))
    };
    let mut out = Vec::new();
    for file in store.all_files().unwrap() {
        for node in store.nodes_by_file(&file.path).unwrap() {
            for e in store.edges_out(&node.id, &[]).unwrap() {
                if e.metadata.as_ref().is_some_and(|m| m.contains_key("synthesizedBy")) {
                    out.push(format!("{} -> {}", at(&e.source), at(&e.target)));
                }
            }
        }
    }
    out.sort();
    out
}

/// The synthesized edges of a cold build of the tree as it is now, in a store of its own.
fn cold(fixture: &Rebind) -> Vec<String> {
    let store = Store::open_writer(&fixture.tree.root.join("cold.db")).unwrap();
    let options = IndexOptions { indexed_at: Some(1_000), ..IndexOptions::default() };
    let built = index_repo(&fixture.root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(built.success, "{built:?}");
    synthesized(&store)
}

/// Cold-builds Drawable.swift and Circle.swift, rewrites Circle.swift to `circle`, checks a cold build of the edited
/// tree gives `expected`, then syncs and returns the synced store's synthesized edges.
fn synced_after_editing_circle(name: &str, circle: &str, expected: &[&str]) -> Vec<String> {
    let fixture = indexed(name, &[("Drawable.swift", DRAWABLE), ("Circle.swift", CIRCLE)]);
    assert_eq!(synthesized(&fixture.store), ["Drawable.swift:6 -> Circle.swift:2"], "the cold build's synthesis");
    fixture.write("Circle.swift", circle);
    assert_eq!(cold(&fixture), expected, "a cold build of the edited tree");
    fixture.sync();
    synthesized(&fixture.store)
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_a_sync_that_adds_an_implementation_synthesizes_its_edge", move || {
        let square = "class Circle: Drawable {\n    func draw() {}\n}\n\nclass Square: Drawable {\n    func draw() {}\n}\n";
        let expected = ["Drawable.swift:6 -> Circle.swift:2", "Drawable.swift:6 -> Circle.swift:6"];
        assert_eq!(synced_after_editing_circle("sync-synth-added", square, &expected), expected);
    });

    cases.check("rit_a_sync_that_drops_a_conformance_drops_its_synthesized_edge", move || {
        let dropped = "class Circle {\n    func draw() {}\n}\n";
        assert!(synced_after_editing_circle("sync-synth-dropped", dropped, &[]).is_empty());
    });
}
