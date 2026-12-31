// codechi:test zit
mod integration {
    use std::collections::BTreeMap;

    use persistence_kit::TypedValue;

    use super::super::stat_paths::stat_paths;
    use crate::database::test_store::{file, node, writer};
    use crate::{StoreBatch, StoreError};

    #[test]
    fn zit_only_same_hash_files_only_untombstoned_rows_are_stat_paths() {
        let (_dir, base) = writer("stat-paths-base");
        let base_files = [file("same.ts", "h"), file("diff.ts", "h"), file("noded.ts", "h"), file("gone.ts", "h")];
        base.write_batch(&StoreBatch { files: &base_files, ..Default::default() }).unwrap();
        let (_overlay_dir, overlay) = writer("stat-paths-overlay");
        let overlay_files = [file("same.ts", "h"), file("diff.ts", "other"), file("noded.ts", "h"), file("gone.ts", "h"), file("new.ts", "h")];
        let nodes = [node("n", "n", "noded.ts", 1)];
        overlay.write_batch(&StoreBatch { files: &overlay_files, nodes: &nodes, ..Default::default() }).unwrap();
        overlay.write_transaction(|rows| {
            rows.insert("path_tombstones", BTreeMap::from([("path".into(), TypedValue::Text("gone.ts".into()))]))
                .map_err(StoreError::Kit)?;
            Ok(())
        }).unwrap();
        let stat: Vec<_> = stat_paths(&overlay, &base).unwrap().into_iter().collect();
        assert_eq!(stat, ["same.ts"]);
    }
}
