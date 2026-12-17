//! When a sync marks synthesis pending (sync-refresh-synthesis; fork 4fdda779 src/index.ts:1226-1228 before the sync
//! writes, 1240-1245 per removed file, 1723-1726 per reopened file), and that a cold build that synthesized clears
//! the mark (`synthesis_step`'s settle). The mark is `SYNTHESIS_PENDING_KEY` in the store's metadata. A sync that
//! resolves reruns synthesis at its end and sets the key back to "0", so the pending-reference and removal cases
//! sync with resolve off and read the "1" it leaves; a rebind runs only in a sync that resolves, so the rebind case
//! reads the rerun instead: Circle's `implements` edge is deleted behind the store's back, and only a rerun drops the
//! synthesized edge that rests on it. Joins a cold build (`index_repo`), a sync (`sync_repo`), the resolve lane's
//! synthesis gate and the store's metadata and synthesis tables.
//!
//! The project, as in tests/resolve/synthesis_refresh.rs: a Swift protocol whose extension's `draw` Circle overrides
//! (one synthesized edge, Drawable.swift:6 -> Circle.swift:2, resting on Circle's `implements` edge); Helper.swift,
//! read by synthesis (it names `class`) and touched by no synthesized edge; util.swift, neither.

use ::index_build::index_repo;
use ::index_engine::sync_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;
use ::shared_model::EdgeKind;
use ::store_handle::Store;

use crate::sync_rebind_support::{indexed, Rebind};

const DRAWABLE: &str = "protocol Drawable {\n    func draw()\n}\n\nextension Drawable {\n    func draw() {}\n}\n";
const CIRCLE: &str = "class Circle: Drawable {\n    func draw() {}\n}\n";
const HELPER: &str = "class Helper {}\n";
const UTIL: &str = "func util() {}\n";

fn files() -> [(&'static str, &'static str); 4] {
    [("Drawable.swift", DRAWABLE), ("Circle.swift", CIRCLE), ("Helper.swift", HELPER), ("util.swift", UTIL)]
}

fn flag(store: &Store) -> Option<String> {
    store.metadata(SYNTHESIS_PENDING_KEY).unwrap()
}

fn has_pending_references(store: &Store) -> bool {
    !store.pending_references_after(0, 1, None).unwrap().is_empty()
}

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

/// One sync of the whole tree with resolution on or off.
fn sync(fixture: &Rebind, resolve: bool) {
    let options = IndexOptions { indexed_at: Some(2_000), resolve, ..IndexOptions::default() };
    let synced = sync_repo(&fixture.root, &fixture.store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(synced.success, "{synced:?}");
}

/// The cold-built project, checked to be at rest: the synthesized edge stored, the key not "1", nothing pending.
fn settled(name: &str, files: &[(&str, &str)]) -> Rebind {
    let fixture = indexed(name, files);
    assert_eq!(synthesized(&fixture.store), ["Drawable.swift:6 -> Circle.swift:2"]);
    assert_ne!(flag(&fixture.store).as_deref(), Some("1"), "the cold build left synthesis pending");
    assert!(!has_pending_references(&fixture.store), "the cold build left references pending");
    fixture
}

/// Deletes Circle's `implements Drawable` edge; both its ends stay stored.
fn drop_conformance(store: &Store) {
    let ids: Vec<i64> = store
        .resolution_edges_by_target_name(&["Drawable"], usize::MAX, None)
        .unwrap()
        .into_iter()
        .filter(|r| r.edge.kind == EdgeKind::Implements)
        .map(|r| r.edge_id)
        .collect();
    assert_eq!(ids.len(), 1, "Circle's one conformance edge");
    assert_eq!(store.delete_edges_by_id(&ids).unwrap(), 1);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    // (4) A cold build whose synthesis ran and wrote an edge leaves the key at "0" (`synthesis_step`'s settle).
    cases.check("rit_a_cold_build_that_synthesized_leaves_the_key_at_0", move || {
        let fixture = settled("sync-flag-cold", &files());
        assert_eq!(flag(&fixture.store).as_deref(), Some("0"));
    });

    // (1) Before it writes anything, a sync over a store with references still pending marks synthesis pending; with
    // resolution off nothing reruns it, so the "1" stays. The edit is to util.swift, which opens nothing itself.
    cases.check("rit_a_sync_with_resolve_off_over_pending_references_leaves_the_key_at_1", move || {
        let tree = crate::support::temp_tree("sync-flag-pending");
        let root = tree.root.join("repo");
        for (path, body) in files() {
            crate::support::write(&root, path, body);
        }
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        let off = IndexOptions { indexed_at: Some(1_000), resolve: false, ..IndexOptions::default() };
        let built = index_repo(&root, &store, &off, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(built.success, "{built:?}");
        assert!(has_pending_references(&store), "a build without resolution leaves its references pending");
        assert_eq!(flag(&store), None, "no synthesis ran, so nothing set the key");
        let fixture = Rebind { tree, root, store };
        fixture.write("util.swift", "func util() {}\n\nfunc other() {}\n");
        sync(&fixture, false);
        assert_eq!(flag(&fixture.store).as_deref(), Some("1"));
    });

    // (2) Removing a file a synthesized edge touches (Circle.swift), or one synthesis read (Helper.swift), marks
    // synthesis pending; util.swift, neither, does not.
    cases.check("rit_removing_a_file_synthesis_touched_or_read_sets_the_key_to_1", move || {
        for (removed, opens) in [("Circle.swift", true), ("Helper.swift", true), ("util.swift", false)] {
            let fixture = settled(&format!("sync-flag-remove-{removed}"), &files());
            fixture.remove(removed);
            sync(&fixture, false);
            let pending = flag(&fixture.store).as_deref() == Some("1");
            assert_eq!(pending, opens, "after removing {removed}, the key is {:?}", flag(&fixture.store));
        }
    });

    // (3) A sync that adds `util` to a new file, more.swift, changes the name's definitions, so its rebind reopens
    // Circle's call into util.swift's `util`. Circle.swift is a file synthesis read, so that marks synthesis pending and
    // the sync's end reruns it: the synthesized edge whose conformance was deleted goes, and the key is no longer "1".
    // A new file that defines another name reopens nothing, and the stale edge stays. Neither more.swift opens synthesis
    // itself (no declaration word, never read by synthesis).
    cases.check("rit_a_rebind_that_reopens_an_edge_from_a_file_synthesis_read_sets_the_key_to_1", move || {
        let calling = "class Circle: Drawable {\n    func draw() {\n        util()\n    }\n}\n";
        let mut project = files();
        project[1] = ("Circle.swift", calling);
        for (more, rerun) in [("func util(_ s: String) {}\n", true), ("func other() {}\n", false)] {
            let fixture = settled(&format!("sync-flag-rebind-{rerun}"), &project);
            assert_eq!(fixture.call_targets("util"), ["util.swift"], "Circle's call binds to util.swift");
            drop_conformance(&fixture.store);
            fixture.write("more.swift", more);
            sync(&fixture, true);
            let left: &[&str] = if rerun { &[] } else { &["Drawable.swift:6 -> Circle.swift:2"] };
            assert_eq!(synthesized(&fixture.store), left, "after adding more.swift as {more:?}");
            assert_ne!(flag(&fixture.store).as_deref(), Some("1"), "a sync that resolved left synthesis pending");
        }
    });
}
