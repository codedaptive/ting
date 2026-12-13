use crate::fixtures::writer;
use graph_api::{IndexLayer, SyncReads};
use graph_data::{IndexCompletion, StoreBatch};
use store_handle::Store;
use store_kit::StoreError;
use store_overlay::LayeredStore;
use store_types::StateRead;

#[test]
fn overlay_job_and_snapshot_belong_to_the_top_layer() {
    let (dir, base) = writer("job-state");
    base.set_metadata("k", "base", 1).unwrap();
    let base_id = base.layer_id();
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    let batch = StoreBatch::default();
    assert_eq!(layer.base_pin().unwrap(), Some(0));
    assert_eq!(layer.own_metadata("k").unwrap(), None);
    assert_eq!(layer.metadata("k").unwrap().as_deref(), Some("base"));
    layer.write_batch_with_metadata(&batch, &[("k", "local")], 2).unwrap();
    assert_eq!(layer.own_metadata("k").unwrap().as_deref(), Some("local"));
    assert!(!layer.copied_in().unwrap());
    assert_eq!(layer.write_count().unwrap(), 0);
    layer.begin_index_job(3).unwrap();
    assert_eq!(layer.own_completion().unwrap(), IndexCompletion::Incomplete);
    assert_eq!(layer.finish_index_job(&batch, &[], 4).unwrap().1, 1);
    assert_eq!(layer.own_completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(layer.completion().unwrap(), IndexCompletion::Unrecorded);
    assert!(matches!(
        layer.finish_index_job_removing(&batch, &[("k", "x")], &["k"], 5),
        Err(StoreError::MetadataSetAndRemoved { .. })
    ));
    assert_eq!(layer.write_count().unwrap(), 1);
    layer.finish_index_job_removing(&batch, &[], &["k"], 6).unwrap();
    let snapshot = layer.read_one_state(|s| s.own_metadata("k")).unwrap();
    let StateRead::Read { states, value } = snapshot else { panic!("no concurrent writer") };
    assert_eq!(value, None);
    assert_eq!(states.len(), 2);
    assert_eq!(states[0].layer, layer.layer_id());
    assert_eq!(states[0].writes, 2);
    assert_eq!(states[1].layer, base_id);
    assert!(matches!(layer.clear_overlay_removing(&["write_count"]), Err(StoreError::ReservedMetadataKey { .. })));
    assert_eq!(layer.base_pin().unwrap(), Some(0));

    let handle = layer.into_store();
    assert_eq!(handle.path(), dir.join("overlay.db"));
    assert!(!handle.copied_in().unwrap());
    handle.begin_index_job(7).unwrap();
    assert_eq!(handle.own_completion().unwrap(), IndexCompletion::Incomplete);
    handle.write_batch_with_metadata(&batch, &[("temp", "value")], 8).unwrap();
    assert_eq!(handle.metadata("temp").unwrap().as_deref(), Some("value"));
    assert_eq!(handle.finish_index_job_removing(&batch, &[], &["temp"], 9).unwrap().1, 3);
    assert_eq!(handle.write_count().unwrap(), 3);
    assert_eq!(handle.metadata("temp").unwrap(), None);
    assert_eq!(handle.own_completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(handle.completion().unwrap(), IndexCompletion::Unrecorded);
}

#[test]
fn opening_missing_and_existing_paths() {
    let (dir, base) = writer("layer-open");
    let path = dir.join("overlay.db");
    let reader = || Box::new(Store::open_reader(base.path()).unwrap());
    assert!(matches!(LayeredStore::open(&path, reader()), Err(StoreError::NoIndex { .. })));
    assert!(matches!(LayeredStore::open_reader(&path, reader()), Err(StoreError::NoIndex { .. })));
    assert!(!path.exists());
    assert!(matches!(LayeredStore::open(base.path(), reader()), Err(StoreError::NotAnOverlay { .. })));
    drop(LayeredStore::create(&path, reader()).unwrap());
    assert!(matches!(LayeredStore::create(&path, reader()), Err(StoreError::LayerExists { .. })));
    let writer = LayeredStore::open(&path, reader()).unwrap();
    writer.clear_overlay_removing(&[]).unwrap();
    assert!(matches!(writer.own_metadata("k"), Err(StoreError::StaleLayer { .. })));
    writer.write_batch_pinned(&StoreBatch::default(), base.content_revision().unwrap()).unwrap();
    assert_eq!(writer.base_pin().unwrap(), Some(base.content_revision().unwrap()));
}
