mod integration {
    use super::super::file_class_count_tests::class_store;
    use super::super::file_class_paths::file_class_paths;
    use crate::database::query::text_eq::text_eq;

    #[test]
    fn zit_file_class_paths_orders_only_matching_paths() {
        let (_dir, store) = class_store("file-class-paths");
        for (path, expected) in [
            (None, vec!["large.yaml", "parser.yaml", "skip.yaml"]),
            (Some("parser.yaml"), vec!["parser.yaml"]),
            (Some("null.ts"), vec![]),
        ] {
            let class = text_eq("files", "language", "yaml");
            let scope = path.map(|p| text_eq("files", "path", p));
            assert_eq!(file_class_paths(&store, class, scope).unwrap(), expected, "{path:?}");
        }
    }
}
