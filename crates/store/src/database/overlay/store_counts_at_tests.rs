mod integration {
    use std::collections::HashSet;

    use shared::Language;

    use super::super::counts_at::CountsAt;
    use crate::database::keys::ReferenceKey;
    use crate::database::test_store::{file, node, reference, writer};
    use crate::StoreBatch;

    #[test]
    fn counts_only_distinct_requested_files_by_language() {
        let (_dir, store) = writer("language-at");
        let mut rust = file("a.rs", "a");
        rust.language = Language::Rust;
        store.write_batch(&StoreBatch {
            files: &[rust, file("b.ts", "b"), file("c.ts", "c")],
            ..Default::default()
        }).unwrap();
        let counts = store.file_language_counts_at(&["a.rs", "a.rs", "b.ts", "missing.ts"]).unwrap();
        assert_eq!(counts.len(), 2);
        assert!(counts.contains(&(Language::Rust, 1)));
        assert!(counts.contains(&(Language::Typescript, 1)));
    }

    #[test]
    fn counts_pending_duplicates_once_per_row_despite_overlapping_keys_and_nodes() {
        let (_dir, store) = writer("pending-hidden");
        let a = reference("a", "hidden", "a.ts");
        let b = reference("b", "override", "b.ts");
        let parked = reference("b", "parked", "b.ts");
        let mut sibling = b.clone();
        sibling.column += 1;
        store.write_batch(&StoreBatch {
            nodes: &[node("a", "a", "a.ts", 1), node("b", "b", "b.ts", 1)],
            files: &[file("a.ts", "a"), file("b.ts", "b")],
            references: &[a.clone(), b.clone(), b.clone(), sibling, parked.clone()],
            ..Default::default()
        }).unwrap();
        store.park_references_by_key(&[ReferenceKey::from(&parked)]).unwrap();
        let overrides = HashSet::from([ReferenceKey::from(&a), ReferenceKey::from(&b), ReferenceKey::from(&parked)]);
        assert_eq!(store.pending_count_hidden(&HashSet::from(["a".into()]), &overrides).unwrap(), 3);
    }

    #[test]
    fn skips_a_page_of_tied_newer_files() {
        let (_dir, store) = writer("latest-excluding");
        let mut excluded = HashSet::new();
        let mut files = vec![file("visible.ts", "visible")];
        files[0].indexed_at = 17;
        for n in 0..300 {
            let path = format!("hidden-{n}.ts");
            let mut hidden = file(&path, "hidden");
            hidden.indexed_at = 42;
            excluded.insert(path);
            files.push(hidden);
        }
        store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
        assert_eq!(store.latest_indexed_at_excluding(&|_| Ok(excluded.clone())).unwrap(), Some(17));
        excluded.remove("hidden-99.ts");
        assert_eq!(store.latest_indexed_at_excluding(&|_| Ok(excluded.clone())).unwrap(), Some(42));
        excluded.insert("hidden-99.ts".into());
        excluded.insert("visible.ts".into());
        assert_eq!(store.latest_indexed_at_excluding(&|_| Ok(excluded.clone())).unwrap(), None);
    }
}
