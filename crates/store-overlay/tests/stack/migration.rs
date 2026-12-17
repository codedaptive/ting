use crate::fixtures::writer;
use ::store_schema::{store_schema, BASE_CONTENT_REVISION_KEY, LAYER_KIND_KEY, LAYER_KIND_OVERLAY};
use graph_api::ReferenceReads;
use graph_data::GraphError;
use persistence_kit::{Storage, TypedValue};
use shared_model::{EdgeKind, ReferenceKind};
use std::collections::BTreeMap;
use store_kit::kit_storage;
use store_overlay::LayeredStore;
use store_writes::upsert_metadata;

#[test]
fn zit_a_version_eight_overlay_with_an_override_is_cleared_unpinned_and_stale() {
    let (dir, base) = writer("copy-ordinal-v8-overlay");
    let path = dir.join("overlay.db");
    let mut schema = store_schema();
    schema.version = 8;
    schema.migrations.retain(|step| step.to_version <= 8);
    let refs = schema.tables.iter_mut().find(|table| table.name == "unresolved_refs").unwrap();
    refs.columns.retain(|column| column.name != "copy_ordinal");
    {
        let kit = kit_storage(&path, 1.0).unwrap();
        kit.open(&schema).unwrap();
        let rows = kit.row_store();
        let pin = base.content_revision().unwrap().to_string();
        upsert_metadata(rows.as_ref(), LAYER_KIND_KEY, LAYER_KIND_OVERLAY, 0).unwrap();
        upsert_metadata(rows.as_ref(), BASE_CONTENT_REVISION_KEY, &pin, 0).unwrap();
        let mut key = BTreeMap::from([
            ("from_node_id".into(), TypedValue::Text("a".into())),
            ("reference_name".into(), TypedValue::Text("x".into())),
            ("reference_kind".into(), TypedValue::Text("calls".into())),
            ("line".into(), TypedValue::Int(1)),
            ("col".into(), TypedValue::Int(2)),
        ]);
        rows.insert("reference_overrides", key.clone()).unwrap();
        key.insert("member_tail".into(), TypedValue::Text("x".into()));
        rows.insert("unresolved_refs", key).unwrap();
    }

    let layer = LayeredStore::open(&path, Box::new(base)).unwrap();
    assert_eq!(layer.base_pin().unwrap(), None);
    let read = layer.references_from("a", &[ReferenceKind::Edge(EdgeKind::Calls)]);
    assert!(matches!(read, Err(GraphError::StaleLayer { pinned: None, .. })), "{read:?}");
    let handle = layer.into_store();
    let db = store_handle::database(&handle);
    assert_eq!(store_reads::metadata(db, LAYER_KIND_KEY).unwrap().as_deref(), Some(LAYER_KIND_OVERLAY));
    for table in ["reference_overrides", "unresolved_refs"] {
        assert_eq!(db.rows().count(table, None).unwrap(), 0, "{table}");
    }
}
