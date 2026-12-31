mod integration {
    use super::super::size_exceeded_predicate::size_exceeded_predicate;
    use super::super::file_class_count::file_class_count;
    use super::super::file_class_count_tests::class_store;
    use crate::database::query::text_eq::text_eq;

    #[test]
    fn zit_size_exceeded_predicate() {
        let (_dir, store) = class_store("size_exceeded_predicate");
        for (path, expected) in [
            (None, 2),
            (Some("large.yaml"), 1),
            (Some("both.ts"), 0),
            (Some("large-nodes.ts"), 0),
        ] {
            let scope = path.map(|p| text_eq("files", "path", p));
            let count = file_class_count(&store, size_exceeded_predicate(), scope).unwrap();
            assert_eq!(count, expected, "{path:?}");
        }
    }
}
