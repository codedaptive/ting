// codechi:test zit
use crate::LayeredStore;

#[test]
fn layered_store_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<LayeredStore>();
}

use crate::database::search::content_revision_key::CONTENT_REVISION_KEY;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::schema::{BASE_CONTENT_EPOCH_KEY, CONTENT_EPOCH_KEY};
use crate::database::test_store::seeded;
use crate::{StoreBatch, StoreError};

#[test]
fn zit_content_epoch_distinguishes_bases_with_equal_revisions() {
    let (dir, base) = seeded("epoch-base-a");
    let revision = base.content_revision().unwrap();
    let epoch = base.metadata(CONTENT_EPOCH_KEY).unwrap();
    let path = dir.join("overlay.db");
    let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
    let (_other_dir, other) = seeded("epoch-base-b");
    upsert_metadata(other.rows().as_ref(), CONTENT_REVISION_KEY, &revision.to_string(), 1).unwrap();
    assert_eq!(other.content_revision().unwrap(), revision);
    assert_eq!(layer.base_pin().unwrap(), Some(revision));
    let pin = layer.own_metadata(BASE_CONTENT_EPOCH_KEY).unwrap();
    let replacement_epoch = other.metadata(CONTENT_EPOCH_KEY).unwrap();
    assert!(epoch.is_some() && replacement_epoch.is_some());
    assert_ne!(replacement_epoch, epoch);
    assert_eq!(pin, epoch);
    drop(layer);
    let reopened = LayeredStore::open(&path, Box::new(other)).unwrap();
    assert!(matches!(reopened.completion(),
        Err(StoreError::StaleLayer { pinned: Some(p), base, .. }) if p == revision && base == revision));
    reopened.write_batch_pinned(&StoreBatch::default(), revision).unwrap();
    assert_eq!(reopened.own_metadata(BASE_CONTENT_EPOCH_KEY).unwrap(), replacement_epoch);
}

mod integration {
    use crate::database::test_store::{node, seeded, writer};
    use crate::database::{Store, StoreError};
    use crate::schema::{LAYER_KIND_KEY, LAYER_KIND_OVERLAY};
    use crate::{FileWrites, LayeredStore, StatsReads, StoreBatch};

    #[test]
    fn zit_create_makes_an_overlay_and_pins_the_base_revision() {
        let (dir, base) = seeded("overlay-create");
        let revision = base.content_revision().unwrap();
        let path = dir.join("overlay.db");
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
        assert!(path.is_file());
        assert_eq!(layer.base_pin().unwrap(), Some(revision));
        let raw = rusqlite::Connection::open(&path).unwrap();
        let kind: String = raw.query_row(
            "SELECT value FROM project_metadata WHERE key = ?1", [LAYER_KIND_KEY], |r| r.get(0),
        ).unwrap();
        assert_eq!(kind, LAYER_KIND_OVERLAY);
    }

    #[test]
    fn zit_create_refuses_an_existing_index_without_changing_its_rows_or_kind() {
        let (_index_dir, index) = seeded("overlay-existing-index");
        let path = index.path().to_path_buf();
        drop(index);
        let (_base_dir, base) = writer("overlay-existing-index-base");
        assert!(matches!(LayeredStore::create(&path, Box::new(base)),
            Err(StoreError::LayerExists { path: p }) if p == path));
        let reader = Store::open_reader(&path).unwrap();
        assert_eq!(reader.counts().unwrap().nodes, 3);
        assert_eq!(reader.metadata(LAYER_KIND_KEY).unwrap(), None);
    }

    #[test]
    fn zit_create_refuses_an_existing_overlay_without_changing_its_pin() {
        let (dir, base) = writer("overlay-existing-layer");
        let path = dir.join("overlay.db");
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
        layer.write_batch_pinned(&StoreBatch::default(), 73).unwrap();
        drop(layer);
        let (_other_dir, other) = writer("overlay-existing-other");
        assert!(matches!(LayeredStore::create(&path, Box::new(other)),
            Err(StoreError::LayerExists { path: p }) if p == path));
        let (_reopen_dir, reopen_base) = writer("overlay-existing-reopen");
        let reopened = LayeredStore::open(&path, Box::new(reopen_base)).unwrap();
        assert_eq!(reopened.base_pin().unwrap(), Some(73));
    }

    #[test]
    fn zit_overlay_has_no_pending_flag_and_its_writes_are_counted() {
        let (dir, base) = writer("create-cold-overlay");
        let db = rusqlite::Connection::open(base.path()).unwrap();
        db.execute("DELETE FROM project_metadata WHERE key = 'search_counts_pending'", []).unwrap();
        let nodes = [node("base", "baseword", "base.ts", 1)];
        base.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        let path = dir.join("overlay.db");
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
        let db = rusqlite::Connection::open(&path).unwrap();
        let flags: i64 = db.query_row("SELECT count(*) FROM project_metadata WHERE key = 'search_counts_pending'", [], |r| r.get(0)).unwrap();
        assert_eq!(flags, 0);
        let nodes = [node("overlay", "overlayword", "overlay.ts", 1)];
        layer.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        let lengths: i64 = db.query_row("SELECT count(*) FROM search_lengths", [], |r| r.get(0)).unwrap();
        assert_eq!(lengths, 1);
        let counts = layer.term_document_counts(&["baseword", "overlayword"], &[]).unwrap();
        assert_eq!(counts["baseword"], 1);
        assert_eq!(counts["overlayword"], 1);
    }
}
