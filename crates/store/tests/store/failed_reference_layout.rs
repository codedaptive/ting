// codechi:test rit
//! Version-seven failed references survive the index migration and remain writable.

use std::path::Path;

use rusqlite::Connection;
use shared::{EdgeKind, Language, ReferenceKind, UnresolvedReference};
use store::{Store, StoreBatch};

use crate::rows::{node, reference};
use crate::temp_dir::TempDir;
use crate::v7_file::v7_file;

fn fresh_file(path: &Path) -> Store {
    let store = Store::open_writer(path).unwrap();
    let nodes = [node("a", "A", "a.rs", 1), node("b", "B", "b.rs", 1)];
    let inputs = [
        ("a", "pkg", "a.rs", EdgeKind::Imports), ("a", "Base", "a.rs", EdgeKind::Extends),
        ("b", "Iface", "b.rs", EdgeKind::Implements), ("b", "run", "b.rs", EdgeKind::Calls),
        ("a", "util.get", "a.rs", EdgeKind::Calls), ("a", "store.get", "a.rs", EdgeKind::Calls),
        ("b", "store.put", "b.rs", EdgeKind::Calls), ("b", "store", "b.rs", EdgeKind::Calls),
        ("missing", "lost.get", "b.rs", EdgeKind::Calls),
    ];
    let refs: Vec<_> = inputs.into_iter().map(|(from, name, file, kind)| {
        let mut row = reference(from, name, file);
        row.reference_kind = ReferenceKind::Edge(kind);
        row
    }).collect();
    store.write_batch(&StoreBatch { nodes: &nodes, references: &refs, ..StoreBatch::default() }).unwrap();
    let mut parked = store.pending_references_after(4, 20, None).unwrap();
    // Parking uses the supplied row id and name; these represent references previously parked on a module.
    for row in &mut parked[1..4] { row.reference_name = "lazy-import:./store".into(); }
    assert_eq!(store.park_references(&parked).unwrap(), 5);
    store
}

type RefView = (i64, String, String, String, String);
fn view(rows: Vec<UnresolvedReference>) -> Vec<RefView> {
    rows.into_iter().map(|r| (r.row_id.unwrap(), r.from_node_id, r.reference_name,
        r.reference_kind.as_str().to_owned(), r.file_path.unwrap())).collect()
}
fn ids(rows: Vec<UnresolvedReference>) -> Vec<i64> {
    rows.into_iter().map(|r| r.row_id.unwrap()).collect()
}

#[test]
fn migration_has_exact_failed_reference_index_layout() {
    let dir = TempDir::new("failed-layout-migration");
    let path = dir.join("old.db");
    v7_file(&path);
    let writer = Store::open_writer(&path).unwrap();
    assert_eq!(writer.schema_version().unwrap(), 11);
    let raw = Connection::open(&path).unwrap();
    let indexes: Vec<(String, String)> = raw.prepare("SELECT name, sql FROM sqlite_master WHERE type='index' AND tbl_name='unresolved_refs' AND name NOT LIKE 'sqlite_%' ORDER BY name").unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
    assert_eq!(indexes.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), [
        "idx_unresolved_failed_module_member", "idx_unresolved_failed_module_name", "idx_unresolved_failed_tail",
        "idx_unresolved_file_path", "idx_unresolved_from_name", "idx_unresolved_name", "idx_unresolved_pending_id",
    ]);
    for (name, sql) in &indexes {
        if name.starts_with("idx_unresolved_failed_") || name == "idx_unresolved_pending_id" {
            assert!(sql.to_uppercase().contains("WHERE"), "{name}: {sql}");
            assert!(sql.contains(if name == "idx_unresolved_pending_id" { "'pending'" } else { "'failed'" }), "{name}: {sql}");
            if name.starts_with("idx_unresolved_failed_module_") { assert!(sql.contains("module_parked"), "{name}: {sql}"); }
        }
    }
}

#[test]
fn migrated_and_fresh_reference_reads_and_requeues_agree() {
    let dir = TempDir::new("failed-layout-answers");
    let path = dir.join("old.db");
    v7_file(&path);
    let old = Store::open_writer(&path).unwrap();
    let fresh = fresh_file(&dir.join("fresh.db"));
    for (after, filter, expected) in [
        (0, None, vec![1, 2, 3, 4]), (0, Some(true), vec![1, 2, 3]),
        (0, Some(false), vec![4]), (2, None, vec![3, 4]),
    ] {
        let a = old.pending_references_after(after, 20, filter).unwrap();
        let b = fresh.pending_references_after(after, 20, filter).unwrap();
        assert_eq!(ids(a.clone()), expected, "after={after}, filter={filter:?}");
        assert_eq!(view(a), view(b), "after={after}, filter={filter:?}");
        let files = vec!["b.rs".to_owned()];
        assert_eq!(view(old.pending_references_in_files_after(&files, after, 20, filter).unwrap()),
            view(fresh.pending_references_in_files_after(&files, after, 20, filter).unwrap()));
    }
    assert_eq!(ids(old.pending_references_in_files_after(&["b.rs".into()], 0, 20, None).unwrap()), [3, 4]);
    let kinds = [EdgeKind::Calls, EdgeKind::Imports, EdgeKind::Extends, EdgeKind::Implements].map(ReferenceKind::Edge);
    assert_eq!(view(old.references_from("a", &kinds).unwrap()), view(fresh.references_from("a", &kinds).unwrap()));
    assert_eq!(view(old.references_from_nodes(&["a", "b", "missing"], &kinds).unwrap()), view(fresh.references_from_nodes(&["a", "b", "missing"], &kinds).unwrap()));
    assert_eq!(ids(old.references_from("a", &kinds).unwrap()), [2, 1, 6, 5]);
    let named = |s: &Store| s.failed_references_named(&["get", "module:store"]).unwrap().into_iter()
        .map(|(r, n)| (r.row_id.unwrap(), n.id)).collect::<Vec<_>>();
    assert_eq!(named(&old), [(5, "a".into()), (6, "a".into()), (7, "b".into()), (8, "b".into())]);
    assert_eq!(named(&old), named(&fresh));
    assert_eq!(view(old.failed_references_from_nodes(&["a", "b", "missing"], &kinds).unwrap()), view(fresh.failed_references_from_nodes(&["a", "b", "missing"], &kinds).unwrap()));
    assert_eq!(old.counts().unwrap(), fresh.counts().unwrap());
    assert_eq!(old.counts().unwrap().pending_references, 4);

    for (names, ceiling, module_ceiling) in [(&["get"][..], 1, 10), (&["store.get", "put"][..], 10, 10)] {
        assert_eq!(old.requeue_retryable_parked_references(names, ceiling, module_ceiling).unwrap(), fresh.requeue_retryable_parked_references(names, ceiling, module_ceiling).unwrap());
        assert_eq!(view(old.pending_references_after(0, 20, None).unwrap()), view(fresh.pending_references_after(0, 20, None).unwrap()));
        assert_eq!(view(old.failed_references_from_nodes(&["a", "b", "missing"], &kinds).unwrap()), view(fresh.failed_references_from_nodes(&["a", "b", "missing"], &kinds).unwrap()));
    }
    assert_eq!(old.requeue_parked_references(Some(&["get"])).unwrap(), fresh.requeue_parked_references(Some(&["get"])).unwrap());
    assert_eq!(old.requeue_parked_references_by_language(Language::Rust, Some(&["store"])).unwrap(), fresh.requeue_parked_references_by_language(Language::Rust, Some(&["store"])).unwrap());
    assert_eq!(old.requeue_parked_references(None).unwrap(), fresh.requeue_parked_references(None).unwrap());
    assert_eq!(ids(old.pending_references_after(0, 20, None).unwrap()), [1,2,3,4,5,6,7,8,9]);
    assert_eq!(view(old.pending_references_after(0, 20, None).unwrap()), view(fresh.pending_references_after(0, 20, None).unwrap()));
    assert_eq!(view(old.failed_references_from_nodes(&["a", "b", "missing"], &kinds).unwrap()), view(fresh.failed_references_from_nodes(&["a", "b", "missing"], &kinds).unwrap()));
}

#[test]
fn migrated_store_can_park_and_delete_file_rows() {
    let dir = TempDir::new("failed-layout-writes");
    let path = dir.join("old.db");
    v7_file(&path);
    let store = Store::open_writer(&path).unwrap();
    let row = store.pending_references_after(3, 1, None).unwrap();
    assert_eq!(store.park_references(&row).unwrap(), 1);
    assert_eq!(ids(store.pending_references_after(0, 20, None).unwrap()), [1, 2, 3]);
    let calls = [ReferenceKind::Edge(EdgeKind::Calls)];
    assert_eq!(ids(store.failed_references_from_nodes(&["b"], &calls).unwrap()), [4, 7, 8]);
    store.delete_file_rows("a.rs").unwrap();
    assert_eq!(ids(store.pending_references_after(0, 20, None).unwrap()), [3]);
    assert_eq!(ids(store.failed_references_from_nodes(&["a", "b", "missing"], &calls).unwrap()), [4, 7, 8, 9]);
}
