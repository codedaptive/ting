// codechi:test zit
use store::layer_file::{LayerFileReads, LayerFileWrites, NodePair, OverrideCause};
use store::{EdgeKey, LayeredStore, Store, StoreBatch, StoreError};

use crate::rows::{call, file, node};
use crate::temp_dir::TempDir;

fn function(id: &str, name: &str, path: &str, line: u32) -> shared::Node {
    let mut row = node(id, name, path, line);
    row.kind = shared::NodeKind::Function;
    row
}

fn layered(dir: &TempDir) -> Store {
    let base = Store::open_writer(&dir.index()).unwrap();
    base.write_batch(&StoreBatch {
        nodes: &[
            function("base-foo", "foo", "a.rs", 1),
            function("base-bar", "bar", "a.rs", 10),
            function("caller", "caller", "b.rs", 1),
        ],
        edges: &[
            call("caller", "base-foo", Some(2)),
            call("caller", "base-bar", Some(3)),
        ],
        files: &[file("a.rs", "base-a"), file("b.rs", "base-b")],
        ..Default::default()
    }).unwrap();
    LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store()
}

fn rewrite(store: &Store, id: &str, name: &str, line: u32) {
    store.replace_file_rows(&["a.rs"], &StoreBatch {
        nodes: &[function(id, name, "a.rs", line)],
        files: &[file("a.rs", id)],
        ..Default::default()
    }).unwrap();
}

fn pair(base: &str, layer: &str) -> NodePair {
    NodePair { base_node_id: base.into(), layer_node_id: layer.into() }
}

fn assert_unpaired_edge_hidden(handle: &Store, target: &str, line: u32) {
    let key = EdgeKey::from(&call("caller", target, Some(line)));
    assert!(handle.edge_overrides().unwrap().iter().any(|entry| entry.hidden == key && entry.causes.contains(&OverrideCause::UnpairedNode(target.into()))));
    assert!(handle.edges_into(&[target], &[]).unwrap().is_empty());
}

#[test]
fn is_layered_and_replace_node_pairs() {
    let dir = TempDir::new("write-pairs-api");
    let plain = Store::open_writer(&dir.index()).unwrap();
    assert!(!Store::is_layered(&plain));
    assert!(matches!(Store::replace_node_pairs(&plain, "a.rs", &[]), Err(StoreError::NotAnOverlay { .. })));
    drop(plain);

    let handle = layered(&dir);
    assert!(Store::is_layered(&handle));
    rewrite(&handle, "layer-renamed", "renamed", 5);
    let expected = pair("base-foo", "layer-renamed");
    assert_eq!(Store::replace_node_pairs(&handle, "a.rs", &[expected.clone()]).unwrap(), 1);
    assert_eq!(handle.pairs_of_base_nodes(&["base-foo"]).unwrap(), [expected]);
}

#[test]
fn replace_file_rows_pairs_and_hides_in_one_write() {
    let dir = TempDir::new("write-pairs-hides");
    let handle = layered(&dir);
    rewrite(&handle, "layer-foo", "foo", 5);

    assert_eq!(handle.pairs_of_base_nodes(&["base-foo", "base-bar"]).unwrap(), [pair("base-foo", "layer-foo")]);
    let overrides = handle.edge_overrides().unwrap();
    let bar = EdgeKey::from(&call("caller", "base-bar", Some(3)));
    let foo = EdgeKey::from(&call("caller", "base-foo", Some(2)));
    assert!(overrides.iter().any(|entry| entry.hidden == bar && entry.causes.contains(&OverrideCause::UnpairedNode("base-bar".into()))));
    assert!(overrides.iter().all(|entry| entry.hidden != foo));
    assert_eq!(handle.edges_into(&["layer-foo"], &[]).unwrap(), [call("caller", "layer-foo", Some(2))]);
    assert!(handle.edges_into(&["base-bar"], &[]).unwrap().is_empty());
}

#[test]
fn a_later_pair_drops_the_earlier_hide() {
    let dir = TempDir::new("write-pairs-repair");
    let handle = layered(&dir);
    rewrite(&handle, "layer-foo", "foo", 5);
    assert_unpaired_edge_hidden(&handle, "base-bar", 3);

    handle.replace_file_rows(&["a.rs"], &StoreBatch {
        nodes: &[function("layer-foo", "foo", "a.rs", 5), function("layer-bar", "bar", "a.rs", 12)],
        files: &[file("a.rs", "layer-bar")],
        ..Default::default()
    }).unwrap();
    let bar = EdgeKey::from(&call("caller", "base-bar", Some(3)));
    assert!(handle.edge_overrides().unwrap().iter().all(|entry| entry.hidden != bar));
    assert_eq!(handle.edges_into(&["layer-bar"], &[]).unwrap(), [call("caller", "layer-bar", Some(3))]);
}

#[test]
fn replace_file_rows_pairs_against_below_not_previous_layer() {
    let dir = TempDir::new("write-pairs-below");
    let handle = layered(&dir);
    rewrite(&handle, "layer-renamed", "renamed", 5);
    rewrite(&handle, "layer-foo-l2", "foo", 9);

    assert_eq!(handle.pairs_of_base_nodes(&["base-foo", "base-bar"]).unwrap(), [pair("base-foo", "layer-foo-l2")]);
}

#[test]
fn replace_file_rows_tombstone_drops_pairs_and_hides_incoming() {
    let dir = TempDir::new("write-pairs-tombstone");
    let handle = layered(&dir);
    rewrite(&handle, "layer-foo", "foo", 5);
    assert_eq!(handle.pairs_of_base_nodes(&["base-foo"]).unwrap(), [pair("base-foo", "layer-foo")]);

    handle.replace_file_rows(&["a.rs"], &StoreBatch::default()).unwrap();
    assert!(handle.pairs_of_base_nodes(&["base-foo", "base-bar"]).unwrap().is_empty());
    for (target, line) in [("base-foo", 2), ("base-bar", 3)] {
        assert_unpaired_edge_hidden(&handle, target, line);
    }
}

macro_rules! layer_mutation_cases {
    ($( $name:ident: $rewrite:literal, |$handle:ident, $batch:ident| $action:block, $pairs:expr, $targets:expr; )*) => {
        $(
            #[test]
            fn $name() {
                let dir = TempDir::new(stringify!($name));
                let $handle = layered(&dir);
                if $rewrite {
                    rewrite(&$handle, "layer-foo", "foo", 5);
                    assert_eq!($handle.pairs_of_base_nodes(&["base-foo"]).unwrap(), [pair("base-foo", "layer-foo")]);
                }
                let $batch = StoreBatch {
                    nodes: &[function("layer-foo", "foo", "a.rs", 5)],
                    files: &[file("a.rs", "layer-foo")],
                    ..Default::default()
                };
                $action
                let expected: Vec<NodePair> = $pairs.into_iter().collect();
                assert_eq!($handle.pairs_of_base_nodes(&["base-foo", "base-bar"]).unwrap(), expected);
                for paired in &expected {
                    let layer_id = paired.layer_node_id.as_str();
                    assert_eq!($handle.edges_into(&[layer_id], &[]).unwrap(), [call("caller", layer_id, Some(2))]);
                }
                for (target, line) in $targets {
                    assert_unpaired_edge_hidden(&$handle, target, line);
                }
            }
        )*
    };
}

layer_mutation_cases! {
    layer_mutation_delete_file_rows_hides_unpaired: true, |handle, _batch| {
        handle.delete_file_rows("a.rs").unwrap();
    }, [], [("base-foo", 2), ("base-bar", 3)];
    layer_mutation_replace_held_paths_tombstone_hides_unpaired: false, |handle, _batch| {
        LayerFileWrites::replace_held_paths(&handle, &["a.rs"], &[], &["a.rs"]).unwrap();
    }, [], [("base-foo", 2), ("base-bar", 3)];
    layer_mutation_replace_node_pairs_unpair_hides_incoming: true, |handle, _batch| {
        assert_eq!(Store::replace_node_pairs(&handle, "a.rs", &[]).unwrap(), 0);
    }, [], [("base-foo", 2)];
    layer_mutation_replace_file_rows_pairs_batch_file_outside_paths: false, |handle, batch| {
        handle.replace_file_rows(&[], &batch).unwrap();
    }, [pair("base-foo", "layer-foo")], [("base-bar", 3)];
    layer_mutation_write_batch_pairs_batch_file_outside_paths: false, |handle, batch| {
        handle.write_batch(&batch).unwrap();
    }, [pair("base-foo", "layer-foo")], [("base-bar", 3)];
}
