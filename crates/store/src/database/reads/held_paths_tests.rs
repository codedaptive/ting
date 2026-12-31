// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use crate::database::test_store::{file, node, writer};
    use crate::{LayeredStore, StoreBatch};

    #[test]
    fn zit_held_paths_exclude_base_and_stat_only_paths() {
        let (dir, base) = writer("store-held-paths");
        let files = [file("changed.ts", "old"), file("deleted.ts", "old"), file("stat.ts", "same"), file("base.ts", "base"), file("noded.ts", "same")];
        base.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
        assert_eq!(base.held_paths().unwrap(), BTreeSet::from(["base.ts".into(), "changed.ts".into(), "deleted.ts".into(), "noded.ts".into(), "stat.ts".into()]));
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        let overlay = [file("changed.ts", "new"), file("stat.ts", "same"), file("noded.ts", "same")];
        handle.write_batch(&StoreBatch { files: &overlay, nodes: &[node("n", "n", "noded.ts", 1)], ..Default::default() }).unwrap();
        handle.delete_file_rows("deleted.ts").unwrap();
        assert_eq!(handle.held_paths().unwrap(), BTreeSet::from(["changed.ts".into(), "deleted.ts".into(), "noded.ts".into()]));
        handle.write_batch(&StoreBatch { files: &[file("own.ts", "own")], ..Default::default() }).unwrap();
        handle.delete_file_rows("own.ts").unwrap();
        assert_eq!(handle.held_paths().unwrap(), BTreeSet::from(["changed.ts".into(), "deleted.ts".into(), "noded.ts".into()]));
    }
}
