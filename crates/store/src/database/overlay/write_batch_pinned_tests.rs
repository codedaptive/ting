// codechi:test zit
mod integration {
    use crate::database::test_store::{file, node, writer};
    use crate::{FileReads, LayeredStore, NodeReads, StoreBatch};

    #[test]
    fn zit_write_batch_pinned_is_all_or_none() {
        let (dir, base) = writer("pinned-batch");
        base.write_batch(&StoreBatch { files: &[file("a.ts", "h1")], ..Default::default() }).unwrap();
        let revision = base.content_revision().unwrap();
        let path = dir.join("overlay.db");
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
        layer.write_batch_pinned(&StoreBatch::default(), revision + 1).unwrap();
        layer.write_batch_pinned(&StoreBatch {
            nodes: &[node("b1", "gamma", "b.ts", 1)], files: &[file("b.ts", "hb")], ..Default::default()
        }, revision).unwrap();
        assert_eq!(layer.base_pin().unwrap(), Some(revision));
        assert_eq!(layer.file_by_path("b.ts").unwrap(), Some(file("b.ts", "hb")));
        assert_eq!(layer.nodes_by_file("b.ts").unwrap(), [node("b1", "gamma", "b.ts", 1)]);

        let raw = rusqlite::Connection::open(&path).unwrap();
        raw.execute_batch("CREATE TRIGGER refuse_file BEFORE INSERT ON files WHEN NEW.path = 'bad.ts' BEGIN SELECT RAISE(ABORT, 'file refused'); END;").unwrap();
        let result = layer.write_batch_pinned(&StoreBatch {
            nodes: &[node("bad", "badname", "bad.ts", 1)], files: &[file("bad.ts", "bad")], ..Default::default()
        }, revision + 1);
        assert!(result.is_err());
        assert_eq!(layer.base_pin().unwrap(), Some(revision));
        assert_eq!(layer.file_by_path("bad.ts").unwrap(), None);
        assert!(layer.nodes_by_file("bad.ts").unwrap().is_empty());
        assert_eq!(layer.file_by_path("b.ts").unwrap(), Some(file("b.ts", "hb")));
    }

    #[test]
    fn zit_an_empty_pinned_batch_replaces_the_pin_and_moves_only_the_overlay_revision() {
        let (dir, base) = writer("pinned-empty-batch");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.write_batch_pinned(&StoreBatch::default(), 81).unwrap();
        assert_eq!(layer.base_pin().unwrap(), Some(81));
        let revision = layer.overlay.revision().unwrap();
        let content = layer.overlay.content_revision().unwrap();
        layer.write_batch_pinned(&StoreBatch::default(), 92).unwrap();
        assert_eq!(layer.base_pin().unwrap(), Some(92));
        assert_eq!(layer.overlay.revision().unwrap(), revision + 1, "the pin commit moves the overlay's revision");
        assert_eq!(layer.overlay.content_revision().unwrap(), content, "and not its content revision");
    }
}
