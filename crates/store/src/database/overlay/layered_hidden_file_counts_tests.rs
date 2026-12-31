// codechi:test zit
mod integration {
    use shared::Language;

    use super::super::tombstone_path::tombstone_path;
    use crate::database::test_store::{file, writer};
    use crate::{LayeredStore, StoreBatch};

    #[test]
    fn zit_hidden_files() {
        let (dir, base) = writer("hidden-files");
        let mut deleted = file("d.ts", "deleted");
        deleted.language = Language::Rust;
        let mut visible = file("b.ts", "base");
        visible.language = Language::Python;
        base.write_batch(&StoreBatch {
            files: &[file("a.ts", "old"), deleted, visible],
            ..Default::default()
        }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.write_batch(&StoreBatch {
            files: &[file("a.ts", "new")],
            ..Default::default()
        }).unwrap();
        layer.overlay.write_transaction(|rows| tombstone_path(rows, "d.ts")).unwrap();
        let shadow = layer.shadowed_reads().unwrap();
        let counts = layer.hidden_file_counts(&shadow).unwrap();
        assert_eq!(counts.len(), 2);
        assert!(counts.contains(&(Language::Typescript, 1)));
        assert!(counts.contains(&(Language::Rust, 1)));
    }
}
