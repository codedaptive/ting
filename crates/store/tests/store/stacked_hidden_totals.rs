// codechi:test zit
use std::collections::BTreeSet;
use std::hash::Hash;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use shared::Language;
use store::layer_file::OverrideCause;
use store::{CountReads, EdgeKey, EdgeWrites, FileWrites, HideCauses, IndexLayer, LayeredStore, OverlayBase, ReferenceKey, ReferenceReads, ReferenceWrites, Store, StoreBatch};

use crate::rows::{call, file, node, reference};
use crate::temp_dir::TempDir;

fn causes<K: Eq + Hash>(key: K, name: &str) -> HideCauses<K> {
    HideCauses::from([(key, BTreeSet::from([OverrideCause::Name(name.into())]))])
}

macro_rules! answers {
    ($layer:expr) => {{
        ($layer.counts().unwrap(), $layer.node_kind_counts().unwrap(), $layer.edge_kind_counts().unwrap(), $layer.file_language_counts().unwrap(), $layer.parsed_file_counts().unwrap())
    }};
}

fn open_stack(base_path: &Path, paths: &[PathBuf]) -> LayeredStore {
    let mut base: Box<dyn OverlayBase> = Box::new(Store::open_writer(base_path).unwrap());
    for path in &paths[..paths.len() - 1] {
        base = Box::new(LayeredStore::open(path, base).unwrap());
    }
    LayeredStore::open(paths.last().unwrap(), base).unwrap()
}

fn stamp(path: &Path, name: &str) -> u64 {
    let value: i64 = Connection::open(path).unwrap().query_row(
        "SELECT count FROM hidden_totals WHERE class = 'stamp' AND name = ?1", [name], |row| row.get(0),
    ).unwrap();
    u64::from_ne_bytes(value.to_ne_bytes())
}

fn fallback(layer: LayeredStore, base_path: &Path, paths: &[PathBuf]) -> LayeredStore {
    let stored = answers!(layer);
    drop(layer);
    Connection::open(paths.last().unwrap()).unwrap().execute("DELETE FROM hidden_totals", []).unwrap();
    let reopened = open_stack(base_path, paths);
    assert_eq!(stored, answers!(reopened));
    reopened
}

fn check(layer: LayeredStore, base_path: &Path, paths: &[PathBuf]) -> LayeredStore {
    let top_path = paths.last().unwrap();
    let db = Connection::open(top_path).unwrap();
    let count: i64 = db.query_row("SELECT count(*) FROM hidden_totals WHERE class = 'stamp'", [], |row| row.get(0)).unwrap();
    assert_eq!(count, i64::try_from(paths.len() + 1).unwrap());
    assert_eq!(stamp(top_path, "content"), layer.content_revision().unwrap());
    assert_eq!(stamp(top_path, "pin"), open_stack(base_path, &paths[..paths.len() - 1]).content_revision().unwrap());
    for i in 1..paths.len() {
        let revision = if i == paths.len() - 1 {
            Store::open_writer(base_path).unwrap().content_revision().unwrap()
        } else {
            open_stack(base_path, &paths[..paths.len() - 1 - i]).content_revision().unwrap()
        };
        assert_eq!(stamp(top_path, &format!("below{i}")), revision);
    }
    let mut after = 0;
    let mut pending = 0;
    loop {
        let page = layer.pending_references_after(after, 5, None).unwrap();
        if page.is_empty() { break; }
        after = page.last().unwrap().row_id.unwrap();
        pending += page.len();
    }
    assert_eq!(layer.counts().unwrap().pending_references, pending);
    drop(db);
    let reopened = fallback(layer, base_path, paths);
    reopened.write_batch(&StoreBatch::default()).unwrap();
    reopened
}

fn seed(base: &Store) {
    let mut nodes = Vec::new();
    let mut files = Vec::new();
    let mut edges = Vec::new();
    let mut references = Vec::new();
    for i in 0..24 {
        let path = format!("base{i:02}.rs");
        let id = format!("b{i:02}");
        nodes.push(node(&id, &id, &path, 1));
        files.push(file(&path, &id));
        edges.push(call(&id, &format!("b{:02}", (i + 1) % 24), Some(1)));
        references.push(reference(&id, "missing", &path));
    }
    let mut unparsed = file("unparsed.ts", "unparsed");
    unparsed.language = Language::Typescript;
    files.push(unparsed);
    base.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, files: &files, references: &references }).unwrap();
}

fn add(store: &dyn FileWrites, path: &str, id: &str) {
    store.write_batch(&StoreBatch {
        nodes: &[node(id, id, path, 1)], files: &[file(path, id)],
        references: &[reference(id, "missing", path)], ..Default::default()
    }).unwrap();
}

#[test]
fn stacked_hidden_totals_writes_and_chain_catch_up() {
    let dir = TempDir::new("stacked-totals-writes");
    let paths = [dir.join("middle.db"), dir.join("top.db")];
    let base = Store::open_writer(&dir.index()).unwrap();
    seed(&base);
    let middle = LayeredStore::create(&paths[0], Box::new(base)).unwrap();
    add(&middle, "middle.rs", "middle");
    let mut top = LayeredStore::create(&paths[1], Box::new(middle)).unwrap();

    for (path, id) in [("top.rs", "top"), ("base00.rs", "shadow-base"), ("middle.rs", "shadow-middle")] {
        add(&top, path, id);
        top = check(top, &dir.index(), &paths);
    }
    top.delete_file_rows("base01.rs").unwrap();
    top = check(top, &dir.index(), &paths);
    assert_eq!(top.delete_edges_by_key(&[EdgeKey::from(&call("b02", "b03", Some(1)))], &causes(EdgeKey::from(&call("b02", "b03", Some(1))), "b03")).unwrap(), 1);
    top = check(top, &dir.index(), &paths);
    assert_eq!(top.park_references_by_key(&[ReferenceKey::from(&reference("b03", "missing", "base03.rs"))], &causes(ReferenceKey::from(&reference("b03", "missing", "base03.rs")), "missing")).unwrap(), 1);
    top = check(top, &dir.index(), &paths);
    assert_eq!(top.delete_references_by_key(&[ReferenceKey::from(&reference("b04", "missing", "base04.rs"))], &causes(ReferenceKey::from(&reference("b04", "missing", "base04.rs")), "missing")).unwrap(), 1);
    top = check(top, &dir.index(), &paths);
    drop(top);

    let middle = open_stack(&dir.index(), &paths[..1]);
    add(&middle, "middle-new.rs", "middle-new");
    let middle_revision = middle.content_revision().unwrap();
    drop(middle);
    let top = open_stack(&dir.index(), &paths);
    top.write_batch_pinned(&StoreBatch::default(), middle_revision).unwrap();
    let top = check(top, &dir.index(), &paths);
    top.write_batch_pinned(&StoreBatch::default(), middle_revision).unwrap();
    let old_base_revision = stamp(&paths[1], "below1");
    drop(top);

    let base = Store::open_writer(&dir.index()).unwrap();
    for (path, id) in [("base00.rs", "base-shadowed-new"), ("base05.rs", "base-visible-new")] {
        base.replace_file_rows(&[path], &StoreBatch { nodes: &[node(id, id, path, 1)], files: &[file(path, id)], references: &[reference(id, "missing-new", path)], ..Default::default() }).unwrap();
    }
    let base_revision = base.content_revision().unwrap();
    assert_ne!(base_revision, old_base_revision);
    drop(base);
    let middle = open_stack(&dir.index(), &paths[..1]);
    middle.write_batch_pinned(&StoreBatch::default(), base_revision).unwrap();
    assert_eq!(middle.content_revision().unwrap(), middle_revision);
    drop(middle);
    let top = open_stack(&dir.index(), &paths);
    assert_eq!(stamp(&paths[1], "below1"), old_base_revision);
    let top = fallback(top, &dir.index(), &paths);
    top.write_batch_pinned(&StoreBatch::default(), middle_revision).unwrap();
    drop(check(top, &dir.index(), &paths));

    let base = Store::open_writer(&dir.index()).unwrap();
    for i in 0..24 {
        let path = format!("base{i:02}.rs");
        let id = format!("rebuilt{i:02}");
        base.replace_file_rows(&[&path], &StoreBatch { nodes: &[node(&id, &id, &path, 1)], files: &[file(&path, &id)], ..Default::default() }).unwrap();
    }
    base.replace_file_rows(&["unparsed.ts"], &StoreBatch::default()).unwrap();
    let base_revision = base.content_revision().unwrap();
    drop(base);
    let middle = open_stack(&dir.index(), &paths[..1]);
    middle.write_batch_pinned(&StoreBatch::default(), base_revision).unwrap();
    let middle_revision = middle.content_revision().unwrap();
    drop(middle);
    let top = open_stack(&dir.index(), &paths);
    top.write_batch_pinned(&StoreBatch::default(), middle_revision).unwrap();
    drop(check(top, &dir.index(), &paths));
}

#[test]
fn stacked_hidden_totals_warm_top_handle_sees_middle_pin_catch_up() {
    let dir = TempDir::new("stacked-totals-warm-top");
    let paths = [dir.join("middle.db"), dir.join("top.db")];
    let base = Store::open_writer(&dir.index()).unwrap();
    seed(&base);
    let base_edges = base.counts().unwrap().edges;
    let middle = LayeredStore::create(&paths[0], Box::new(base)).unwrap();
    add(&middle, "middle.rs", "middle");
    let middle_revision = middle.content_revision().unwrap();
    let top = LayeredStore::create(&paths[1], Box::new(middle)).unwrap();
    add(&top, "base00.rs", "top-shadow");
    Connection::open(&paths[1]).unwrap().execute("DELETE FROM hidden_totals", []).unwrap();
    let _warm = answers!(top);

    let base = Store::open_writer(&dir.index()).unwrap();
    let edges = [call("replacement", "b02", Some(1)), call("replacement", "b03", Some(2)), call("replacement", "b04", Some(3))];
    base.replace_file_rows(&["base00.rs"], &StoreBatch {
        nodes: &[node("replacement", "replacement", "base00.rs", 1)],
        files: &[file("base00.rs", "replacement")], edges: &edges, ..Default::default()
    }).unwrap();
    assert_ne!(base.counts().unwrap().edges, base_edges);
    let revision = base.content_revision().unwrap();
    drop(base);
    let middle = open_stack(&dir.index(), &paths[..1]);
    middle.write_batch_pinned(&StoreBatch::default(), revision).unwrap();
    assert_eq!(middle.content_revision().unwrap(), middle_revision);
    drop(middle);

    assert_eq!(answers!(top), answers!(open_stack(&dir.index(), &paths)));
}

#[test]
fn stacked_hidden_totals_four_deep() {
    let dir = TempDir::new("stacked-totals-four");
    let paths = [dir.join("first.db"), dir.join("second.db"), dir.join("top.db")];
    let base = Store::open_writer(&dir.index()).unwrap();
    seed(&base);
    let first = LayeredStore::create(&paths[0], Box::new(base)).unwrap();
    add(&first, "first.rs", "first");
    let second = LayeredStore::create(&paths[1], Box::new(first)).unwrap();
    add(&second, "second.rs", "second");
    let top = LayeredStore::create(&paths[2], Box::new(second)).unwrap();
    add(&top, "base00.rs", "top-shadow");
    drop(check(top, &dir.index(), &paths));
}
