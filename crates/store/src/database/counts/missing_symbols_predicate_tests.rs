mod integration {
    use super::super::missing_symbols_predicate::missing_symbols_predicate;
    use super::super::file_class_count::file_class_count;
    use super::super::file_class_count_tests::class_store;
    use crate::database::query::text_eq::text_eq;

    #[test]
    fn zit_missing_symbols_predicate() {
        let (_dir, store) = class_store("missing_symbols_predicate");
        for (path, expected) in [
            (None, 7),
            (Some("null.ts"), 1),
            (Some("empty.ts"), 1),
            (Some("parser.yaml"), 1),
            (Some("skip.yaml"), 0),
            (Some("error-nodes.ts"), 0),
            (Some("parse.ts"), 1),
            (Some("zero.ts"), 1),
            (Some("error.ts"), 1),
            (Some("broken.ts"), 1),
        ] {
            let scope = path.map(|p| text_eq("files", "path", p));
            let count = file_class_count(&store, missing_symbols_predicate(), scope).unwrap();
            assert_eq!(count, expected, "{path:?}");
        }
    }
}
