// codechi:test rit
//! Tests of `DetectionContext` as a `ResolutionContext`: the graph queries, which are pure, at the top level; the disk
//! queries (existence, directories, symlinks) under a temp root in `mod integration`. The bounded read is a cross-crate
//! integration test in `crates/tessera/tests/sync/index_detection_context.rs`.

use std::path::Path;

use super::detection_context::DetectionContext;
use ::resolve_base::context::ResolutionContext;
use ::source_files::DiskFileSource;

#[test]
fn zut_graph_queries_are_empty() {
    let context = DetectionContext::new(Path::new("/nonexistent/detect-context-nodes"), &[], &DiskFileSource);
    assert!(context.get_nodes_in_file("a").is_empty());
    assert!(context.get_nodes_by_name("a").is_empty());
    assert!(context.get_nodes_by_qualified_name("a").is_empty());
    assert!(context.get_node_by_id("a").is_none());
    assert!(context.get_supertype_nodes("a").is_empty());
    assert!(context.get_unresolved_supertype_names("a").is_empty());
}

mod integration {
    use super::*;

    use ::repo_state::git::temp_dir;

    #[cfg(unix)]
    #[test]
    fn zit_symlink_to_outside_root_is_not_read() {
        use std::os::unix::fs::symlink;
        let root = temp_dir("detect-context-symlink");
        let outside = temp_dir("detect-context-outside");
        std::fs::write(outside.join("secret"), "secret").unwrap();
        symlink(outside.join("secret"), root.join("link")).unwrap();
        let context = DetectionContext::new(&root, &[], &DiskFileSource);
        assert_eq!(context.read_file("link"), None);
        assert!(!context.file_exists("link"));
    }

    #[test]
    fn zit_file_exists_counts_a_contained_directory() {
        let fixture = temp_dir("detect-context-exists-directory");
        let root = fixture.join("root");
        std::fs::create_dir_all(root.join("a/b")).unwrap();
        std::fs::create_dir_all(fixture.join("a/b")).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(fixture.join("a"), root.join("outside-link")).unwrap();
        let context = DetectionContext::new(&root, &[], &DiskFileSource);
        assert!(!context.file_exists("missing"));
        assert!(!context.file_exists("../a/b"));
        assert!(!context.file_exists(root.join("a/b").to_str().unwrap()));
        #[cfg(unix)]
        assert!(!context.file_exists("outside-link"));
        assert!(context.file_exists("a/b"));
    }

    #[test]
    fn zit_disk_queries_count_directories_as_existing_and_sort_children() {
        let root = temp_dir("detect-context-disk");
        std::fs::create_dir_all(root.join("dirs/z")).unwrap();
        std::fs::create_dir_all(root.join("dirs/a")).unwrap();
        std::fs::write(root.join("dirs/file"), "text").unwrap();
        let context = DetectionContext::new(&root, &[], &DiskFileSource);
        assert!(context.file_exists("dirs/file"));
        assert!(context.file_exists("dirs"));
        assert!(!context.file_exists("missing"));
        assert!(context.is_directory(""));
        assert!(context.is_directory("dirs"));
        assert!(!context.is_directory("dirs/file"));
        assert_eq!(context.list_directories("dirs"), ["a", "z"]);
        assert!(context.list_directories("missing").is_empty());
        assert!(context.list_directories("dirs/file").is_empty());
    }
}
