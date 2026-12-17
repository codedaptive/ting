use crate::fixtures::*;
use crate::handle::base;
use shared_model::{Edge, EdgeKind, Language};
use store_handle::Store;
use store_overlay::LayeredStore;
/// The eight row-id calls on the handle, each fed ids a handle read handed out: the base edge `a1 -> a2` and the
/// base reference `missing` by their base ids, the overlay's own references and edge by their layered ids.
#[test]
fn handle_row_id_calls_answer_without_writing_the_base() {
    let (dir, base) = base("handle-row-ids");
    let base_path = base.path().to_path_buf();
    let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
    let base_edge = edge("a1", "a2", EdgeKind::Calls, Some(1));
    let by_name = handle.resolution_edges_by_target_name(&["beta"], 500, None).unwrap();
    assert_eq!(by_name.iter().map(|found| &found.edge).collect::<Vec<_>>(), [&base_edge]);
    let by_language = handle.resolution_edges_by_source_language(Language::Typescript).unwrap();
    assert_eq!(by_language, by_name);

    let requeued = [reference("a1", "beta", "a.ts"), reference("a1", "gamma", "a.ts")];
    assert_eq!(handle.replace_edges_with_references(&[by_name[0].edge_id], &requeued).unwrap(), 1);
    let pending = handle.pending_references_after(0, 10, None).unwrap();
    let named = |name: &str| pending.iter().find(|found| found.reference_name == name).unwrap().clone();
    assert_eq!(handle.park_references(&[named("missing")]).unwrap(), 1);
    assert!(handle.failed_references_with_full_name(&["miss"]).unwrap().is_empty());
    let failed = handle.failed_references_with_full_name(&["missing"]).unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].0.reference_name, "missing");
    assert_eq!(failed[0].1.id, "a1");
    assert_eq!(handle.delete_references_by_row_id(&[named("gamma").row_id.unwrap()]).unwrap(), 1);

    let ref_name = serde_json::Map::from_iter([("refName".to_string(), serde_json::Value::from("beta"))]);
    let resolved = Edge { metadata: Some(ref_name), ..base_edge.clone() };
    let report = handle.persist_resolve_batch(&[resolved.clone()], &[named("beta").row_id.unwrap()], &[]).unwrap();
    assert_eq!((report.written.edges, report.deleted, report.parked), (1, 1, 0));
    let through = handle.resolution_edges_through("a.ts", &["beta"]).unwrap();
    assert_eq!(
        through.iter().map(|(found, file)| (&found.edge, file.as_str())).collect::<Vec<_>>(),
        [(&resolved, "a.ts")]
    );
    assert_eq!(handle.delete_edges_by_id(&[through[0].0.edge_id]).unwrap(), 1);
    drop(handle);
    let base = Store::open_reader(&base_path).unwrap();
    let counts = base.counts().unwrap();
    assert_eq!((counts.edges, counts.pending_references), (1, 1));
    assert_eq!(base.edges_out("a1", &[]).unwrap(), [edge("a1", "a2", EdgeKind::Calls, Some(1))]);
}

#[test]
fn handle_metadata_overlay_wins() {
    let (dir, base) = base("handle-metadata");
    base.set_metadata("k1", "base1", 1).unwrap();
    base.set_metadata("k2", "base2", 1).unwrap();
    let base_path = base.path().to_path_buf();
    let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
    assert_eq!(handle.metadata("k1").unwrap().as_deref(), Some("base1"));
    handle.set_metadata("k1", "over1", 2).unwrap();
    for (key, expected) in [("k1", Some("over1")), ("k2", Some("base2")), ("k3", None)] {
        assert_eq!(handle.metadata(key).unwrap().as_deref(), expected, "{key}");
    }
    drop(handle);
    assert_eq!(Store::open_reader(&base_path).unwrap().metadata("k1").unwrap().as_deref(), Some("base1"));
}
