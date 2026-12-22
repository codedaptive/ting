// codechi:test zit
use std::path::Path;
use std::sync::Arc;

use store::{
    open_connections, open_shared_base_reader, open_shared_layer_reader, CountReads, FileWrites,
    LayeredStore, NodeReads, Store, StoreBatch, STORE_READERS,
};

use crate::rows::{file, node};
use crate::temp_dir::TempDir;

fn write_base(path: &Path) {
    let writer = Store::open_writer(path).unwrap();
    writer
        .write_batch(&StoreBatch {
            files: &[file("base_a.rs", "base-a"), file("base_b.rs", "base-b")],
            nodes: &[
                node("base-a", "alpha", "base_a.rs", 1),
                node("base-b", "beta", "base_b.rs", 1),
            ],
            ..StoreBatch::default()
        })
        .unwrap();
}

fn write_layers(dir: &TempDir) {
    let base = dir.index();
    write_base(&base);
    for (layer, path, id, name) in [
        ("l1.db", "first.rs", "first", "one"),
        ("l2.db", "second.rs", "second", "two"),
    ] {
        let writer = LayeredStore::create(
            &dir.join(layer),
            Box::new(Store::open_reader(&base).unwrap()),
        )
        .unwrap();
        writer
            .write_batch(&StoreBatch {
                files: &[file(path, id)],
                nodes: &[node(id, name, path, 1)],
                ..StoreBatch::default()
            })
            .unwrap();
    }
}

#[test]
fn shared_base_is_reused_by_two_layers_and_closes_after_the_last_holder() {
    let dir = TempDir::new("shared-base-lifetime");
    write_layers(&dir);
    let base = dir.index();
    assert_eq!(open_connections(&base), 0);
    assert_eq!(STORE_READERS, 4);
    let b1 = open_shared_base_reader(&base).unwrap();
    let b2 = open_shared_base_reader(&base).unwrap();
    assert!(Arc::ptr_eq(&b1, &b2));
    assert_eq!(open_connections(&base), 4);

    let l1 = LayeredStore::open_reader(&dir.join("l1.db"), Arc::clone(&b1)).unwrap();
    let l2 = LayeredStore::open_reader(&dir.join("l2.db"), b2).unwrap();
    assert_eq!(open_connections(&base), 4);
    drop(b1);
    assert_eq!(open_connections(&base), 4);
    drop(l1);
    assert_eq!(open_connections(&base), 4);
    drop(l2);
    assert_eq!(open_connections(&base), 0);
    let fresh = open_shared_base_reader(&base).unwrap();
    assert_eq!(open_connections(&base), 4);
    drop(fresh);
    assert_eq!(open_connections(&base), 0);
}

#[test]
fn shared_base_layer_reads_match_plain_readers_and_isolate_each_layer() {
    let dir = TempDir::new("shared-base-answers");
    write_layers(&dir);
    let base = dir.index();
    let shared = open_shared_base_reader(&base).unwrap();
    for (layer, own_id, own_name, own_path, other_id) in [
        ("l1.db", "first", "one", "first.rs", "second"),
        ("l2.db", "second", "two", "second.rs", "first"),
    ] {
        let path = dir.join(layer);
        let actual = LayeredStore::open_reader(&path, Arc::clone(&shared)).unwrap();
        let plain = LayeredStore::open_reader(
            &path,
            Box::new(Store::open_reader(&base).unwrap()),
        )
        .unwrap();
        for (id, expected) in [
            ("base-a", Some(node("base-a", "alpha", "base_a.rs", 1))),
            ("base-b", Some(node("base-b", "beta", "base_b.rs", 1))),
            (own_id, Some(node(own_id, own_name, own_path, 1))),
            (other_id, None),
        ] {
            assert_eq!(actual.node_by_id(id).unwrap(), expected, "{layer}: {id}");
            assert_eq!(plain.node_by_id(id).unwrap(), expected, "{layer}: {id}");
        }
        assert_eq!(actual.counts().unwrap(), plain.counts().unwrap());
        assert_eq!(actual.counts().unwrap().nodes, 3);
        assert_eq!(actual.counts().unwrap().files, 3);
    }
}

#[test]
fn shared_layer_is_keyed_by_its_below_handle_and_closes() {
    let dir = TempDir::new("shared-layer-lifetime");
    write_layers(&dir);
    let base = dir.index();
    let other_base = dir.join("other-base.db");
    write_base(&other_base);
    let below = open_shared_base_reader(&base).unwrap();
    let other_below = open_shared_base_reader(&other_base).unwrap();
    let path = dir.join("l1.db");
    assert_eq!(open_connections(&path), 0);
    let first = open_shared_layer_reader(&path, Arc::clone(&below)).unwrap();
    let second = open_shared_layer_reader(&path, Arc::clone(&below)).unwrap();
    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(open_connections(&path), 4);
    let different = open_shared_layer_reader(&path, other_below).unwrap();
    assert!(!Arc::ptr_eq(&first, &different));
    drop(first);
    drop(second);
    drop(different);
    assert_eq!(open_connections(&path), 0);
}
