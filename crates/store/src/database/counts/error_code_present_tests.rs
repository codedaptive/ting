mod integration {
    use super::super::error_code_present::error_code_present;
    use super::super::file_class_count::file_class_count;
    use super::super::file_class_count_tests::class_store;
    use crate::database::query::text_eq::text_eq;

    #[test]
    fn zit_error_code_present() {
        let (_dir, store) = class_store("error_code_present");
        for (path, expected) in [
            (None, 5),
            (Some("message.ts"), 0),
            (Some("lookalike.ts"), 0),
            (Some("nodes.ts"), 1),
        ] {
            let scope = path.map(|p| text_eq("files", "path", p));
            let count = file_class_count(&store, error_code_present("no_extractor"), scope).unwrap();
            assert_eq!(count, expected, "{path:?}");
        }
    }
}
