//! `StoreContext` joined to a real `Store` and project disk: separate read/method profiles, failed reads,
//! first-error retention, an empty initial profile, rooted disk reads and uncached file-catalogue lookups.

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_store::{ContextProfile, MemoBounds, StoreContext};
use ::shared_model::{FileRecord, Language};
use ::store_location::DATABASE_FILENAME;
use graph_data::GraphError;
use ::graph_data::StoreBatch;

#[test]
fn rit_store_context_keeps_failed_store_reads_without_memoizing_them() {
    let t = crate::support::temp_store("base-failed-read");
    let database = t.root().parent().unwrap().join("index").join(DATABASE_FILENAME);
    let connection = rusqlite::Connection::open(database).expect("open the fixture database");
    connection
        .execute_batch("DROP TABLE nodes;")
        .expect("remove the fixture nodes table");
    drop(connection);
    let ctx = StoreContext::new(&t.store, t.root());

    assert!(ctx.get_nodes_by_name("a").is_empty());
    assert!(
        ctx.errors.take().is_some(),
        "the failed store read must be kept"
    );
    assert!(ctx.get_nodes_by_name("a").is_empty());
    let profile = ctx.profile();
    assert_eq!(profile.reads["nodes_by_name"].calls, 2);
    assert_eq!(profile.methods["get_nodes_by_name"].memo_hits, 0);
}

#[test]
fn rit_store_context_keeps_the_first_store_error_and_takes_it_once() {
    let t = crate::support::temp_store("base-first-error");
    let ctx = StoreContext::new(&t.store, t.root());

    assert_eq!(ctx.errors.keep(Ok(vec![1, 2])), [1, 2]);
    assert!(ctx.errors.take().is_none());
    assert!(ctx
        .errors.keep::<Vec<String>>(Err(GraphError::ReadOnly))
        .is_empty());
    assert!(ctx
        .errors.keep::<Option<String>>(Err(GraphError::Backend("second".into())))
        .is_none());
    assert!(matches!(ctx.errors.take(), Some(GraphError::ReadOnly)));
    assert!(ctx.errors.take().is_none());
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_store_context_counts_store_reads_and_methods_in_separate_tables", || {
        let t = crate::support::temp_store("base-separate-profile-tables");
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.get_nodes_by_name("a").is_empty());
        assert!(ctx.get_nodes_by_name("b").is_empty());

        let profile = ctx.profile();
        assert_eq!(profile.methods["get_nodes_by_name"].calls, 2);
        assert_eq!(profile.methods["get_nodes_by_name"].memo_hits, 0);
        assert_eq!(profile.reads.get("nodes_by_name").map_or(0, |c| c.calls), 0);
        assert_eq!(profile.reads["distinct_node_names"].calls, 1);
        assert_eq!(profile.reads["distinct_node_names"].memo_hits, 0);
        assert!(!profile.methods.contains_key("distinct_node_names"));
        assert!(!profile.methods.contains_key("nodes_by_name"));
        assert!(!profile.reads.contains_key("get_nodes_by_name"));
    }),
    ("rit_store_context_starts_with_an_empty_profile_on_a_real_store", || {
        let t = crate::support::temp_store("base-empty-profile");
        let ctx = StoreContext::new(&t.store, t.root());
        assert_eq!(ctx.profile(), ContextProfile::default());
    }),
    ("rit_store_context_reads_project_disk_paths_under_the_root", || {
        let t = crate::support::temp_store("base-rooted-disk");
        t.write("src/a.ts", "x");
        t.write("top.txt", "y");
        t.write("lines.txt", "one\r\ntwo\nthree\n");
        let ctx = StoreContext::new(&t.store, t.root());

        assert_eq!(ctx.read_file("src/a.ts").as_deref(), Some("x"));
        assert_eq!(ctx.read_file("top.txt").as_deref(), Some("y"));
        for (path, expected) in [("lines.txt", &["one", "two", "three", ""][..])] {
            let first = ::resolve_base_model::context::file_lines(&ctx, path).unwrap();
            let second = ::resolve_base_model::context::file_lines(&ctx, path).unwrap();
            assert_eq!(&*first, expected);
            assert!(std::sync::Arc::ptr_eq(&first, &second));
        }
        assert!(ctx.is_directory(""));
        assert_eq!(ctx.list_directories(""), ["src"]);
    }),
    ("rit_store_context_with_memos_off_looks_up_store_files_without_reading_the_catalogue", || {
        let t = crate::support::temp_store("base-no-file-list");
        let files = ["b.ts", "a.ts"].map(|path| FileRecord {
            path: path.into(),
            content_hash: "h".into(),
            language: Language::Typescript,
            size: 1,
            modified_at: 0,
            indexed_at: 0,
            node_count: 0,
            errors: None,
            generated: None,
        });
        t.store
            .write_batch(&StoreBatch {
                files: &files,
                ..StoreBatch::default()
            })
            .expect("write the fixture file catalogue");
        let ctx = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());

        assert!(ctx.is_indexed_file("a.ts"));
        assert!(!ctx.is_indexed_file("c.ts"));
        let profile = ctx.profile();
        assert_eq!(profile.reads["file_by_path"].calls, 2);
        assert!(!profile.reads.contains_key("all_files"));
    }),
];
