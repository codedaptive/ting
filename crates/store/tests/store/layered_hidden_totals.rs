// codechi:test zit
use std::collections::BTreeSet;
use std::hash::Hash;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use store::layer_file::OverrideCause;
use store::{CountReads, EdgeKey, EdgeWrites, FileWrites, HideCauses, IndexLayer, LayeredStore, OverlayBase, ReferenceKey, ReferenceWrites, Store, StoreBatch, SynthesisWrites};

use crate::rows::{call, file, node, reference};
use crate::temp_dir::TempDir;

fn causes<K: Eq + Hash>(key: K, name: &str) -> HideCauses<K> {
    HideCauses::from([(key, BTreeSet::from([OverrideCause::Name(name.into())]))])
}

fn base(dir: &TempDir) -> Store {
    let base = Store::open_writer(&dir.index()).unwrap();
    let nodes = [node("a1", "a1", "a.rs", 1), node("a2", "a2", "a.rs", 2), node("b1", "b1", "b.rs", 1), node("b2", "b2", "b.rs", 2)];
    let edges = [call("a1", "b1", Some(1)), call("b2", "a2", Some(2))];
    let files = [file("a.rs", "old-a"), file("b.rs", "old-b")];
    let references = [reference("a1", "missing_a", "a.rs"), reference("b1", "missing_b", "b.rs")];
    base.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, files: &files, references: &references }).unwrap();
    base
}

fn open_stack(base_path: &Path, layers: &[PathBuf]) -> LayeredStore {
    let mut base: Box<dyn OverlayBase> = Box::new(Store::open_writer(base_path).unwrap());
    for path in &layers[..layers.len() - 1] {
        base = Box::new(LayeredStore::open(path, base).unwrap());
    }
    LayeredStore::open(layers.last().unwrap(), base).unwrap()
}

fn check(layer: LayeredStore, base_path: &Path, layers: &[PathBuf], expected_nodes: usize) -> LayeredStore {
    let stored = (layer.counts().unwrap(), layer.node_kind_counts().unwrap(), layer.edge_kind_counts().unwrap(), layer.file_language_counts().unwrap(), layer.parsed_file_counts().unwrap());
    assert_eq!(stored.0.nodes, expected_nodes);
    drop(layer);
    let db = Connection::open(layers.last().unwrap()).unwrap();
    let stamps: i64 = db.query_row("SELECT count(*) FROM hidden_totals WHERE class = 'stamp' AND name IN ('pin', 'content')", [], |row| row.get(0)).unwrap();
    assert_eq!(stamps, 2);
    db.execute("DELETE FROM hidden_totals", []).unwrap();
    drop(db);
    let reopened = open_stack(base_path, layers);
    let fallback = (reopened.counts().unwrap(), reopened.node_kind_counts().unwrap(), reopened.edge_kind_counts().unwrap(), reopened.file_language_counts().unwrap(), reopened.parsed_file_counts().unwrap());
    assert_eq!(stored, fallback);
    reopened
}

fn check_stacked(layer: LayeredStore, base_path: &Path, layers: &[PathBuf], expected_nodes: usize, expected_files: usize) {
    let first = (layer.counts().unwrap(), layer.node_kind_counts().unwrap(), layer.edge_kind_counts().unwrap(), layer.file_language_counts().unwrap(), layer.parsed_file_counts().unwrap());
    assert_eq!((first.0.nodes, first.0.files), (expected_nodes, expected_files));
    drop(layer);
    let db = Connection::open(layers.last().unwrap()).unwrap();
    let stamps: i64 = db.query_row("SELECT count(*) FROM hidden_totals WHERE class = 'stamp' AND name IN ('pin', 'content', 'below1')", [], |row| row.get(0)).unwrap();
    assert_eq!(stamps, 3);
    db.execute("DELETE FROM hidden_totals", []).unwrap();
    drop(db);
    let reopened = open_stack(base_path, layers);
    let second = (reopened.counts().unwrap(), reopened.node_kind_counts().unwrap(), reopened.edge_kind_counts().unwrap(), reopened.file_language_counts().unwrap(), reopened.parsed_file_counts().unwrap());
    assert_eq!(first, second);
}

fn primed(layer: LayeredStore) -> LayeredStore {
    let nodes = [node("z1", "z1", "z.rs", 1)];
    layer.write_batch(&StoreBatch { nodes: &nodes, files: &[file("z.rs", "z")], ..Default::default() }).unwrap();
    layer
}

fn shadow_a(layer: &LayeredStore) {
    let nodes = [node("overlay-a", "overlay-a", "a.rs", 1)];
    let files = [file("a.rs", "new-a")];
    layer.write_batch(&StoreBatch { nodes: &nodes, files: &files, ..Default::default() }).unwrap();
}

#[test]
fn layered_hidden_totals_shadowed_path() {
    let dir = TempDir::new("hidden-shadow");
    let paths = [dir.join("overlay.db")];
    let layer = primed(LayeredStore::create(&paths[0], Box::new(base(&dir))).unwrap());
    shadow_a(&layer);
    assert_eq!((layer.counts().unwrap().edges, layer.counts().unwrap().pending_references), (0, 1));
    check(layer, &dir.index(), &paths, 4);
}

#[test]
fn layered_hidden_totals_tombstone() {
    let dir = TempDir::new("hidden-tombstone");
    let paths = [dir.join("overlay.db")];
    let layer = primed(LayeredStore::create(&paths[0], Box::new(base(&dir))).unwrap());
    layer.delete_file_rows("b.rs").unwrap();
    assert_eq!((layer.counts().unwrap().edges, layer.counts().unwrap().files), (0, 2));
    check(layer, &dir.index(), &paths, 3);
}

#[test]
fn layered_hidden_totals_stat_only() {
    let dir = TempDir::new("hidden-stat");
    let paths = [dir.join("overlay.db")];
    let layer = primed(LayeredStore::create(&paths[0], Box::new(base(&dir))).unwrap());
    layer.write_batch(&StoreBatch { files: &[file("b.rs", "old-b")], ..Default::default() }).unwrap();
    assert_eq!(layer.counts().unwrap().edges, 2);
    check(layer, &dir.index(), &paths, 5);
}

#[test]
fn layered_hidden_totals_edge_override() {
    let dir = TempDir::new("hidden-edge-override");
    let paths = [dir.join("overlay.db")];
    let layer = primed(LayeredStore::create(&paths[0], Box::new(base(&dir))).unwrap());
    layer.delete_edges_by_key(&[EdgeKey::from(&call("a1", "b1", Some(1)))], &causes(EdgeKey::from(&call("a1", "b1", Some(1))), "b1")).unwrap();
    assert_eq!(layer.counts().unwrap().edges, 1);
    check(layer, &dir.index(), &paths, 5);
}

#[test]
fn layered_hidden_totals_reference_override() {
    let dir = TempDir::new("hidden-reference");
    let paths = [dir.join("overlay.db")];
    let layer = primed(LayeredStore::create(&paths[0], Box::new(base(&dir))).unwrap());
    layer.park_references_by_key(&[ReferenceKey::from(&reference("a1", "missing_a", "a.rs"))], &causes(ReferenceKey::from(&reference("a1", "missing_a", "a.rs")), "missing_a")).unwrap();
    assert_eq!(layer.counts().unwrap().pending_references, 1);
    check(layer, &dir.index(), &paths, 5);
}

#[test]
fn layered_hidden_totals_retryable_requeue() {
    let dir = TempDir::new("hidden-retryable");
    let paths = [dir.join("overlay.db")];
    let base = base(&dir);
    let failed = [reference("a1", "a.hot", "a.rs"), reference("a2", "a.hot", "a.rs"), reference("b1", "b.rare", "b.rs")];
    base.write_batch(&StoreBatch { references: &failed, ..Default::default() }).unwrap();
    let keys: Vec<_> = failed.iter().map(ReferenceKey::from).collect();
    assert_eq!(base.park_references_by_key(&keys, &HideCauses::new()).unwrap(), 3);
    let layer = primed(LayeredStore::create(&paths[0], Box::new(base)).unwrap());
    let own = reference("z1", "z.local", "z.rs");
    layer.write_batch(&StoreBatch { references: std::slice::from_ref(&own), ..Default::default() }).unwrap();
    assert_eq!(layer.park_references_by_key(&[ReferenceKey::from(&own)], &HideCauses::new()).unwrap(), 1);
    assert_eq!(layer.counts().unwrap().pending_references, 2);
    assert_eq!(layer.requeue_retryable_parked_references(&["hot", "rare", "local"], 1, 5).unwrap(), 2);
    assert_eq!(layer.counts().unwrap().pending_references, 4);
    check(layer, &dir.index(), &paths, 5);
}

#[test]
fn layered_hidden_totals_duplicate_edge() {
    let dir = TempDir::new("hidden-edge-duplicate");
    let paths = [dir.join("overlay.db")];
    let layer = primed(LayeredStore::create(&paths[0], Box::new(base(&dir))).unwrap());
    layer.write_batch(&StoreBatch { edges: &[call("a1", "b1", Some(1))], ..Default::default() }).unwrap();
    assert_eq!(layer.counts().unwrap().edges, 2);
    check(layer, &dir.index(), &paths, 5);
}

#[test]
fn layered_hidden_totals_return_paths() {
    let dir = TempDir::new("hidden-return");
    let paths = [dir.join("overlay.db")];
    let layer = primed(LayeredStore::create(&paths[0], Box::new(base(&dir))).unwrap());
    shadow_a(&layer);
    layer.delete_file_rows("b.rs").unwrap();
    let layer = check(layer, &dir.index(), &paths, 2);
    let handle = layer.into_store();
    handle.return_paths_to_base(&["a.rs", "b.rs"]).unwrap();
    drop(handle);
    let layer = open_stack(&dir.index(), &paths);
    assert_eq!(layer.counts().unwrap().edges, 2);
    check(layer, &dir.index(), &paths, 5);
}

#[test]
fn layered_hidden_totals_three_deep() {
    let dir = TempDir::new("hidden-three-deep");
    let paths = [dir.join("middle.db"), dir.join("top.db")];
    let middle = primed(LayeredStore::create(&paths[0], Box::new(base(&dir))).unwrap());
    shadow_a(&middle);
    let top = primed(LayeredStore::create(&paths[1], Box::new(middle)).unwrap());
    top.delete_file_rows("b.rs").unwrap();
    check_stacked(top, &dir.index(), &paths, 2, 2);
    let middle = open_stack(&dir.index(), &paths[..1]);
    check(middle, &dir.index(), &paths[..1], 4);
}

#[test]
fn layered_hidden_totals_stacked_pin_catch_up() {
    let dir = TempDir::new("hidden-stacked-catch-up");
    let paths = [dir.join("middle.db"), dir.join("top.db")];
    let base = base(&dir);
    let nodes = [node("d1", "d1", "d.rs", 1)];
    let files = [file("d.rs", "d")];
    let edges = [call("b1", "b2", Some(4)), call("b2", "b1", Some(5)), call("d1", "d1", Some(6))];
    base.write_batch(&StoreBatch { nodes: &nodes, files: &files, edges: &edges, ..Default::default() }).unwrap();
    let middle = primed(LayeredStore::create(&paths[0], Box::new(base)).unwrap());
    shadow_a(&middle);
    let middle_revision = middle.content_revision().unwrap();
    let top = LayeredStore::create(&paths[1], Box::new(middle)).unwrap();
    let nodes = [node("top-b", "top-b", "b.rs", 1)];
    let files = [file("b.rs", "top-b")];
    top.write_batch(&StoreBatch { nodes: &nodes, files: &files, ..Default::default() }).unwrap();
    drop(top);

    let writer = Store::open_writer(&dir.index()).unwrap();
    let nodes = [node("b-new", "b-new", "b.rs", 1)];
    let files = [file("b.rs", "new-b")];
    let edges = [call("b-new", "a1", Some(3)), call("b-new", "b-new", Some(7))];
    writer.replace_file_rows(&["b.rs"], &StoreBatch { nodes: &nodes, files: &files, edges: &edges, ..Default::default() }).unwrap();
    let revision = writer.content_revision().unwrap();
    drop(writer);

    let middle = open_stack(&dir.index(), &paths[..1]);
    middle.write_batch_pinned(&StoreBatch::default(), revision).unwrap();
    assert_eq!(middle.content_revision().unwrap(), middle_revision);
    drop(middle);
    let top = open_stack(&dir.index(), &paths);
    let counts = top.counts().unwrap();
    assert_eq!((counts.nodes, counts.files, counts.edges), (4, 4, 1));
    assert_eq!(top.edge_kind_counts().unwrap(), vec![(::shared::EdgeKind::Calls, 1)]);
    let stale = (top.counts().unwrap(), top.node_kind_counts().unwrap(), top.edge_kind_counts().unwrap(), top.file_language_counts().unwrap(), top.parsed_file_counts().unwrap());
    drop(top);
    let db = Connection::open(&paths[1]).unwrap();
    db.execute("DELETE FROM hidden_totals", []).unwrap();
    drop(db);
    let top = open_stack(&dir.index(), &paths);
    let fallback = (top.counts().unwrap(), top.node_kind_counts().unwrap(), top.edge_kind_counts().unwrap(), top.file_language_counts().unwrap(), top.parsed_file_counts().unwrap());
    assert_eq!(stale, fallback);
    top.write_batch_pinned(&StoreBatch::default(), middle_revision).unwrap();
    check_stacked(top, &dir.index(), &paths, 4, 4);
    let middle = open_stack(&dir.index(), &paths[..1]);
    check(middle, &dir.index(), &paths[..1], 4);
}

#[test]
fn layered_hidden_totals_base_catch_up() {
    let dir = TempDir::new("hidden-catch-up");
    let paths = [dir.join("overlay.db")];
    let layer = primed(LayeredStore::create(&paths[0], Box::new(base(&dir))).unwrap());
    shadow_a(&layer);
    let layer = check(layer, &dir.index(), &paths, 4);
    let writer = Store::open_writer(&dir.index()).unwrap();
    let nodes = [node("base-new", "base-new", "a.rs", 1)];
    let files = [file("a.rs", "base-new")];
    let edges = [call("b1", "base-new", Some(3))];
    writer.replace_file_rows(&["a.rs"], &StoreBatch { nodes: &nodes, files: &files, edges: &edges, ..Default::default() }).unwrap();
    let revision = writer.content_revision().unwrap();
    layer.write_batch_pinned(&StoreBatch::default(), revision).unwrap();
    let pin: i64 = Connection::open(&paths[0]).unwrap().query_row("SELECT count FROM hidden_totals WHERE class = 'stamp' AND name = 'pin'", [], |row| row.get(0)).unwrap();
    assert_eq!(u64::try_from(pin).unwrap(), revision);
    assert_eq!(layer.counts().unwrap().edges, 1);
    check(layer, &dir.index(), &paths, 4);
}

#[test]
fn layered_hidden_totals_fresh_handle() {
    let dir = TempDir::new("hidden-fresh");
    let paths = [dir.join("overlay.db")];
    let layer = primed(LayeredStore::create(&paths[0], Box::new(base(&dir))).unwrap());
    shadow_a(&layer);
    let before = layer.counts().unwrap();
    drop(layer);
    let reopened = open_stack(&dir.index(), &paths);
    assert_eq!(reopened.counts().unwrap(), before);
    check(reopened, &dir.index(), &paths, 4);
}

#[test]
fn layered_hidden_totals_write_kinds() {
    let dir = TempDir::new("hidden-write-kinds");
    let paths = [dir.join("overlay.db")];
    let base = Store::open_writer(&dir.index()).unwrap();
    let nodes = [node("a", "a", "a.ts", 1), node("b", "b", "b.ts", 1)];
    let files = [file("a.ts", "a"), file("b.ts", "b")];
    let edges: Vec<_> = (1..=10).map(|i| call("a", "b", Some(i))).collect();
    let mut references: Vec<_> = (0..10).map(|i| reference("a", &format!("call{i}"), "a.ts")).collect();
    let parked = reference("a", "parked", "a.ts");
    references.push(parked.clone());
    base.write_batch(&StoreBatch { nodes: &nodes, files: &files, edges: &edges, references: &references }).unwrap();
    assert_eq!(base.park_references_by_key(&[ReferenceKey::from(&parked)], &HideCauses::new()).unwrap(), 1);
    let mut layer = primed(LayeredStore::create(&paths[0], Box::new(base)).unwrap());

    macro_rules! compare {
        ($step:literal, $nodes:expr) => {{
            eprintln!("checking {}", $step);
            layer = check(layer, &dir.index(), &paths, $nodes);
            let path = format!("prime-{}.rs", $step);
            layer.write_batch(&StoreBatch { files: &[file(&path, &path)], ..Default::default() }).unwrap();
        }};
    }

    assert_eq!(layer.park_references_by_key(&[ReferenceKey::from(&references[0])], &causes(ReferenceKey::from(&references[0]), "call0")).unwrap(), 1);
    assert_eq!(layer.counts().unwrap().pending_references, 9);
    compare!("park", 3);

    assert_eq!(layer.requeue_parked_references(Some(&["parked", "call0"])).unwrap(), 2);
    assert_eq!(layer.counts().unwrap().pending_references, 11);
    compare!("requeue", 3);

    assert_eq!(layer.delete_references_by_key(&[ReferenceKey::from(&references[0])], &causes(ReferenceKey::from(&references[0]), "call0")).unwrap(), 1);
    assert_eq!(layer.counts().unwrap().pending_references, 10);
    compare!("delete-reference", 3);

    let resolved = call("b", "a", Some(11));
    let handle = layer.into_store();
    handle.persist_resolve_batch(std::slice::from_ref(&resolved), &[], &[], &HideCauses::new()).unwrap();
    drop(handle);
    layer = open_stack(&dir.index(), &paths);
    assert_eq!(layer.counts().unwrap().edges, 11);
    compare!("persist-resolve", 3);

    assert_eq!(layer.delete_edges_by_key(&[EdgeKey::from(&resolved)], &causes(EdgeKey::from(&resolved), "a")).unwrap(), 1);
    assert_eq!(layer.counts().unwrap().edges, 10);
    compare!("delete-edge", 3);

    let new_reference = reference("b", "replacement", "b.ts");
    assert_eq!(layer.replace_edges_by_key_with_references(&[EdgeKey::from(&edges[0])], &[new_reference], &causes(EdgeKey::from(&edges[0]), "b")).unwrap(), 1);
    assert_eq!(layer.counts().unwrap().edges, 9);
    compare!("replace-edge", 3);

    let added_nodes = [node("new", "new", "new.ts", 1)];
    let added_files = [file("new.ts", "new")];
    layer.write_batch_with_metadata(&StoreBatch { nodes: &added_nodes, files: &added_files, ..Default::default() }, &[("last", "new.ts")], 1).unwrap();
    compare!("metadata", 4);

    let mut synthesized = call("a", "b", Some(20));
    synthesized.kind = ::shared::EdgeKind::References;
    synthesized.metadata = serde_json::json!({"synthesizedBy": "test"}).as_object().cloned();
    layer.replace_synthesized_edges(&[synthesized], &["a.ts"]).unwrap();
    assert_eq!(layer.counts().unwrap().edges, 10);
    compare!("synthesis", 4);

    layer.replace_file_rows(&["b.ts"], &StoreBatch::default()).unwrap();
    assert_eq!(layer.counts().unwrap().edges, 0);
    compare!("replace-file", 3);

    layer.delete_file_rows("new.ts").unwrap();
    assert_eq!(layer.counts().unwrap().nodes, 2);
    compare!("delete-file", 2);
}
