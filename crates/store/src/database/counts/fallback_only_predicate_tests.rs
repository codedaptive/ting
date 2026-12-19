mod integration {
    use super::super::fallback_only_predicate::fallback_only_predicate;
    use super::super::file_class_count::file_class_count;
    use super::super::file_class_count_tests::class_store;
    use crate::database::query::text_eq::text_eq;

    #[test]
    fn zit_fallback_only_predicate() {
        let (_dir, store) = class_store("fallback_only_predicate");
        for (path, expected) in [
            (None, 3),
            (Some("both.ts"), 1),
            (Some("nodes.ts"), 1),
            (Some("all.ts"), 0),
            (Some("broken.ts"), 0),
        ] {
            let scope = path.map(|p| text_eq("files", "path", p));
            let count = file_class_count(&store, fallback_only_predicate(), scope).unwrap();
            assert_eq!(count, expected, "{path:?}");
        }
    }
}
