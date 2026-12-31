// codechi:test rit
mod integration {
    use ::repo_state::git::temp_dir;
    use ::resolve_base::context::ResolutionContext;
    use ::source_files::DiskFileSource;

    use super::super::index_test_support::write;
    use super::super::DetectionContext;

    #[test]
    fn zit_detection_context_probed_lists_each_probed_path_once_sorted() {
        let root = temp_dir("detection-context-probed");
        write(&root, "b.txt", "b\n");
        write(&root, "dir/sub/x.txt", "x\n");
        let files = vec!["b.txt".to_string(), "unprobed.txt".to_string()];
        let context = DetectionContext::new(&root, &files, &DiskFileSource);
        assert!(context.probed().is_empty(), "a new context has probed nothing");
        context.read_file("b.txt");
        context.read_file("b.txt");
        context.file_exists("missing.txt");
        context.is_directory("dir");
        context.list_directories("dir");
        context.get_all_files();
        context.is_indexed_file("unprobed.txt");
        assert_eq!(context.probed(), ["b.txt", "dir", "missing.txt"]);
    }
}
