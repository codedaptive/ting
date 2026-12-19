mod integration {
    use super::super::no_extractor_predicate::no_extractor_predicate;
    use super::super::file_class_count::file_class_count;
    use super::super::file_class_count_tests::class_store;
    use crate::database::query::text_eq::text_eq;

    #[test]
    fn zit_no_extractor_predicate() {
        let (_dir, store) = class_store("no_extractor_predicate");
        for (path, expected) in [
            (None, 2),
            (Some("nodes.ts"), 0),
            (Some("all.ts"), 1),
            (Some("error.ts"), 0),
        ] {
            let scope = path.map(|p| text_eq("files", "path", p));
            let count = file_class_count(&store, no_extractor_predicate(), scope).unwrap();
            assert_eq!(count, expected, "{path:?}");
        }
    }
}
