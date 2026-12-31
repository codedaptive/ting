use crate::context::ResolutionContext;

pub(crate) fn assert_source_reads(context: &dyn ResolutionContext) {
    assert!(context.file_source().is_some());
    for (path, text, directory, exists) in [
        ("dir/b.rs", Some("fn b() {}"), false, true),
        ("missing", None, false, false),
        ("bad.txt", None, false, true),
        ("dir", None, true, true),
        ("link.txt", Some("0123456789"), false, true),
        ("dirlink", None, true, true),
        ("broken", None, false, false),
    ] {
        assert_eq!(context.read_file(path).as_deref(), text, "read_file {path}");
        assert_eq!(context.is_directory(path), directory, "is_directory {path}");
        assert_eq!(context.file_exists(path), exists, "file_exists {path}");
    }
    for (path, expected) in [("dir", vec!["sub"]), ("missing", vec![])] {
        assert_eq!(
            context.list_directories(path),
            expected,
            "list_directories {path}"
        );
    }
}
