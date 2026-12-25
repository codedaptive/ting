// codechi:test zit
use std::path::Path;

use graph::graph::reader::GraphReader;
use shared::git::canonical_path;
use shared::test_support::TempDir;
use shared::NodeKind;
use store::location::{database_path, search_index_file_path};
use store::{LayeredStore, Store, StoreBatch};
use tool_support::project::IndexedProject;

use crate::indexed_repo::fixture_slot::fixture_slot;
use crate::project::{file, node};

fn build_base(base_db: &Path, name: &str) {
    let nodes = [node("base", NodeKind::Function, name, "base.rs", 1)];
    let writer = Store::open_writer(&base_db).unwrap();
    writer.write_batch(&StoreBatch {
        nodes: &nodes,
        files: &[file("base.rs")],
        ..StoreBatch::default()
    }).unwrap();
    writer.close().unwrap();
    {
        let mut search = search::search::corpus::SearchWriter::open(&search_index_file_path(&base_db)).unwrap();
        search.rebuild(&nodes).unwrap();
        let revision = Store::open_reader(&base_db).unwrap().content_revision().unwrap();
        search.stamp_content_revision(revision).unwrap();
    }
}

fn create_overlay(overlay: &Path, base_db: &Path) {
    let layer = LayeredStore::create(
        &database_path(overlay),
        Box::new(Store::open_reader(base_db).unwrap()),
    ).unwrap();
    drop(layer);
}

#[test]
fn zit_two_folders_over_one_base_hold_one_base_reader() {
    let _slot = fixture_slot();
    let dir = TempDir::new("shared-base-reader");
    let base = dir.path.join("base");
    let overlay_a = dir.path.join("overlay-a");
    let overlay_b = dir.path.join("overlay-b");
    for root in [&base, &overlay_a, &overlay_b] {
        std::fs::create_dir_all(root).unwrap();
    }

    let base_db = database_path(&canonical_path(&base));
    build_base(&base_db, "BaseOnly");
    for overlay in [&overlay_a, &overlay_b] {
        create_overlay(overlay, &base_db);
    }

    assert_eq!(store::open_connections(&base_db), 0);
    let a = IndexedProject::open_overlay(&overlay_a, &[base.clone()]).unwrap();
    let b = IndexedProject::open_overlay(&overlay_b, &[base.clone()]).unwrap();
    assert_eq!(store::open_connections(&base_db), store::STORE_READERS);
    for project in [&a, &b] {
        let found = project.graph().nodes_by_name("BaseOnly");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "base");
    }
    drop(a);
    assert_eq!(store::open_connections(&base_db), store::STORE_READERS);
    drop(b);
    assert_eq!(store::open_connections(&base_db), 0);
}

#[test]
fn zit_a_rebuilt_base_gets_a_new_shared_reader() {
    let _slot = fixture_slot();
    let dir = TempDir::new("rebuilt-shared-base-reader");
    let base = dir.path.join("base");
    let overlay_a = dir.path.join("overlay-a");
    let overlay_b = dir.path.join("overlay-b");
    for root in [&base, &overlay_a, &overlay_b] {
        std::fs::create_dir_all(root).unwrap();
    }

    let base_db = database_path(&canonical_path(&base));
    build_base(&base_db, "OldBase");
    create_overlay(&overlay_a, &base_db);
    let a = IndexedProject::open_overlay(&overlay_a, &[base.clone()]).unwrap();
    assert_eq!(store::open_connections(&base_db), store::STORE_READERS);

    for entry in std::fs::read_dir(base_db.parent().unwrap()).unwrap() {
        let entry = entry.unwrap();
        if [".gitignore", "writer.pid", "rebuild.pid"]
            .iter()
            .any(|name| entry.file_name() == *name)
        {
            continue;
        }
        std::fs::remove_file(entry.path()).unwrap();
    }
    build_base(&base_db, "NewBase");
    create_overlay(&overlay_b, &base_db);
    let b = IndexedProject::open_overlay(&overlay_b, &[base.clone()]).unwrap();
    assert_eq!(b.graph().nodes_by_name("NewBase").len(), 1);
    assert!(b.graph().nodes_by_name("OldBase").is_empty());
    assert_eq!(store::open_connections(&base_db), 2 * store::STORE_READERS);

    drop(a);
    assert_eq!(store::open_connections(&base_db), store::STORE_READERS);
    drop(b);
    assert_eq!(store::open_connections(&base_db), 0);
}
