// codechi:test zit
mod integration {
    use std::collections::BTreeMap;

    use persistence_kit::TypedValue;

    use super::super::shadowed_paths::shadowed_paths;
    use crate::database::test_store::{file, writer};
    use crate::{StoreBatch, StoreError};

    #[test]
    fn zit_held_files_and_tombstones_are_both_shadowed() {
        let (_dir, overlay) = writer("shadowed-paths");
        overlay.write_batch(&StoreBatch { files: &[file("held.ts", "h")], ..Default::default() }).unwrap();
        overlay.write_transaction(|rows| {
            rows.insert("path_tombstones", BTreeMap::from([("path".into(), TypedValue::Text("gone.ts".into()))]))
                .map_err(StoreError::Kit)?;
            Ok(())
        }).unwrap();
        let paths: Vec<_> = shadowed_paths(&overlay).unwrap().into_iter().collect();
        assert_eq!(paths, ["gone.ts", "held.ts"]);
    }

    #[test]
    fn zit_an_empty_overlay_shadows_nothing() {
        let (_dir, overlay) = writer("shadowed-paths-empty");
        assert!(shadowed_paths(&overlay).unwrap().is_empty());
    }
}
