use std::path::Path;

use ::index_build::index_repo;
use ::index_types::IndexOptions;
use index_data::IndexPhase;
use ::index_search::NoSearchSink;
use ::index_status::{FRAMEWORKS_AT_INDEX_KEY, FRAMEWORKS_SINCE_INDEX_KEY, RESOLVER_FRAMEWORKS_AT_INDEX_KEY};
use ::store_handle::Store;

use crate::support::{temp_tree, write};

fn project(root: &Path) {
    write(root, "Package.swift", "// dependency: vapor\n");
    write(root, "Sources/App/main.swift", "func main() {}\n");
}

fn options() -> IndexOptions<'static> {
    IndexOptions { threads: 1, window: 1, resolve: false, ..IndexOptions::default() }
}

fn assert_stamp(store: &Store, extracted: &str, resolver: &str) {
    for (key, expected) in [
        (FRAMEWORKS_AT_INDEX_KEY, extracted),
        (FRAMEWORKS_SINCE_INDEX_KEY, ""),
        (RESOLVER_FRAMEWORKS_AT_INDEX_KEY, resolver),
    ] {
        assert_eq!(store.metadata(key).unwrap().as_deref(), Some(expected), "{key}");
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_framework_detect_once_marker_edited_after_the_scan_stamps_the_post_edit_set", move || {
        let tree = temp_tree("detect-once-edited");
        let root = tree.root.join("repo");
        project(&root);
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        let mut changed = false;
        let result = index_repo(&root, &store, &options(), &mut NoSearchSink, &mut |progress| {
            if !changed && progress.phase == IndexPhase::Parsing {
                write(&root, "Package.swift", "// no framework dependency\n");
                changed = true;
            }
        }, None).unwrap();
        assert!(result.success, "{result:?}");
        assert!(changed);
        assert_stamp(&store, r#"["vapor"]"#, "[]");
    });

    // Pins reuse and its stat blind spot: a second detection would see the rewritten marker.
    cases.check("zit_framework_detect_once_a_marker_rewritten_with_the_same_size_and_mtime_reuses_the_post_scan_detection", move || {
        let tree = temp_tree("detect-once-same-stat");
        let root = tree.root.join("repo");
        project(&root);
        let marker = root.join("Package.swift");
        let modified = std::fs::metadata(&marker).unwrap().modified().unwrap();
        let replacement = "// nothing here: nil\n";
        assert_eq!(replacement.len(), "// dependency: vapor\n".len());
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        let mut changed = false;
        let result = index_repo(&root, &store, &options(), &mut NoSearchSink, &mut |progress| {
            if !changed && progress.phase == IndexPhase::Parsing {
                write(&root, "Package.swift", replacement);
                std::fs::File::options().write(true).open(&marker).unwrap().set_modified(modified).unwrap();
                changed = true;
            }
        }, None).unwrap();
        assert!(result.success, "{result:?}");
        assert!(changed);
        assert_stamp(&store, r#"["vapor"]"#, r#"["vapor"]"#);
    });

    cases.check("zit_framework_detect_once_cold_index_preserves_stamp", move || {
        let tree = temp_tree("detect-once-unchanged");
        let root = tree.root.join("repo");
        project(&root);
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        let result = index_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_stamp(&store, r#"["vapor"]"#, r#"["vapor"]"#);
    });

    cases.check("zit_framework_detect_once_rechecks_when_indexed_paths_differ", move || {
        let tree = temp_tree("detect-once-stale-path");
        let root = tree.root.join("repo");
        project(&root);
        write(&root, "Sources/App/legacy.m", "void legacy(void) {}\n");
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        let first = index_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(first.success, "{first:?}");
        std::fs::remove_file(root.join("Sources/App/legacy.m")).unwrap();
        let second = index_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(second.success, "{second:?}");
        assert!(store.all_files().unwrap().iter().any(|file| file.path == "Sources/App/legacy.m"));
        assert_stamp(&store, r#"["vapor"]"#, r#"["swift-objc-bridge","vapor"]"#);
    });
}
