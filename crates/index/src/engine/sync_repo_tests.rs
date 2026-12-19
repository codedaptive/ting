// codechi:test rit
use std::sync::atomic::AtomicBool;

use super::engine_test_support::{built, later, put, set_mtime, snapshot, wipe, with_hash};
use ::shared::{EdgeKind, ExtractionError, FileRecord, Severity};
use ::store::{Store, StoreBatch};
use ::repo_state::git::temp_dir;
use crate::index_repo;
use crate::sync_repo;
use crate::IndexOptions;
use crate::IndexPhase;
use crate::NoSearchSink;
use crate::RecordingSearchSink;
use crate::ResolutionOutcome;
use crate::SinkCall;
use crate::SyncResult;

/// The fork's wiped-row fixture (`kernel-retry-materialize.test.ts`): a function, and a class whose method calls it.
const ADAPTER: &str = "def target_fn(root, mission_path):\n    return (root, mission_path)\n\nclass Adapter:\n    def adapt(self):\n        return target_fn(1, 2)\n";

// A grouped use emits the two full bindings and one generic `crate` reference.
const A: &str = "use crate::{helper, other};\n\npub fn a() {\n    helper();\n    other();\n}\n";
const LIB: &str = "mod a;\nmod b;\nmod c;\npub use crate::{b::helper, c::other};\n";
const MOVED_LIB: &str = "mod a;\nmod b;\nmod d;\npub use crate::{b::helper, d::other};\n";

/// `a.rs` calls the crate's re-exported `helper` and `other`. Updating the root's re-export when `c.rs` moves to
/// `d.rs` keeps the caller unchanged and its imports valid, so the sync still tests reattachment and resurrection.
const FILES: [(&str, &str); 4] = [
    ("a.rs", A), ("b.rs", "pub fn helper() {}\n"), ("c.rs", "pub fn other() {}\n"), ("lib.rs", LIB),
];

/// A cold build of `root` as it is now, resolved, every row stamped `indexed_at` 1.
fn cold(root: &std::path::Path) -> (::repo_state::git::test_dir::TestDir, Store) {
    let dir = temp_dir("sync-repo-cold");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let options = IndexOptions { indexed_at: Some(1), ..IndexOptions::default() };
    index_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    (dir, store)
}

fn sync(root: &std::path::Path, store: &Store) -> SyncResult {
    let options = IndexOptions { indexed_at: Some(1), ..IndexOptions::default() };
    let result = sync_repo(root, store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    result
}

pub(super) fn mark_extraction_error(store: &Store, code: &str) -> FileRecord {
    let before = wipe(store, "a.rs");
    assert!(before.node_count > 0);
    let record = FileRecord {
        node_count: 0,
        errors: Some(vec![ExtractionError {
            message: "extraction failed".into(),
            file_path: Some("a.rs".into()),
            line: None,
            column: None,
            severity: Severity::Error,
            code: Some(code.into()),
        }]),
        ..before
    };
    store.write_batch(&StoreBatch { files: &[record.clone()], ..StoreBatch::default() }).unwrap();
    assert!(store.nodes_by_file("a.rs").unwrap().is_empty());
    record
}

mod integration {
    use super::*;

    #[test]
    fn rit_an_edit_an_add_and_a_delete_leave_the_store_a_cold_build_would_and_one_sidecar_batch() {
        let (root, store) = built("sync-repo", &FILES);
        put(&root, "b.rs", "// moved\n\npub fn helper() {}\n");
        put(&root, "c.rs", "");
        put(&root, "d.rs", "pub fn other() {}\n");
        put(&root, "lib.rs", MOVED_LIB);
        later(&root, "lib.rs"); // MOVED_LIB is LIB's size, so only the mtime tells the rewrite apart unread
        let options = IndexOptions { indexed_at: Some(1), ..IndexOptions::default() };
        let mut sink = RecordingSearchSink::default();
        let result = sync_repo(&root, &store, &options, &mut sink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!((result.added.clone(), result.modified.clone(), result.removed.clone()), (
            vec!["d.rs".to_string()],
            vec!["b.rs".to_string(), "lib.rs".to_string()],
            vec!["c.rs".to_string()]
        ));
        assert_eq!((result.files_checked, result.unchanged), (4, 1));
        assert!(matches!(result.extraction.resolution, ResolutionOutcome::Ran(_)));
        let (_cold_dir, cold_store) = cold(&root);
        assert_eq!(snapshot(&store), snapshot(&cold_store));
        let ids = |path: &str| store.nodes_by_file(path).unwrap().into_iter().map(|n| n.id).collect::<Vec<_>>();
        assert_eq!(
            sink.calls,
            vec![
                SinkCall::Begin,
                SinkCall::ReplaceFile { path: "d.rs".into(), node_ids: ids("d.rs") },
                SinkCall::ReplaceFile { path: "b.rs".into(), node_ids: ids("b.rs") },
                SinkCall::ReplaceFile { path: "lib.rs".into(), node_ids: ids("lib.rs") },
                SinkCall::RemoveFile { path: "c.rs".into() },
                SinkCall::Stamp { revision: store.content_revision().unwrap() },
                SinkCall::Commit,
            ]
        );
    }

    #[test]
    fn rit_edges_follow_a_moved_target_and_rebind_from_a_deleted_one_then_rebind_by_the_moved_name() {
        let (root, store) = built("sync-repo-resolve", &FILES);
        assert_eq!(store.edges_out_of(&[&a_id(&store)], &[EdgeKind::Calls]).unwrap().len(), 2, "both calls resolved");
        assert_eq!(store.counts().unwrap().pending_references, 0);

        put(&root, "b.rs", "// moved\n\npub fn helper() {}\n");
        put(&root, "c.rs", "");
        put(&root, "d.rs", "pub fn other() {}\n");
        put(&root, "lib.rs", MOVED_LIB);
        later(&root, "lib.rs"); // MOVED_LIB is LIB's size, so only the mtime tells the rewrite apart unread
        let result = sync(&root, &store);
        // Each target has the caller's call edge and full-binding import edge.
        assert_eq!((result.edges_reattached, result.references_resurrected), (2, 2), "{result:?}");
        let ResolutionOutcome::Ran(run) = &result.extraction.resolution else {
            panic!("{:?}", result.extraction.resolution)
        };
        // The first pass tries lib.rs's three re-export references: two are deleted and the generic `crate` is parked.
        // a.rs's two references were resurrected from its edges into the replaced and removed nodes during re-extraction,
        // before the first pass, which skips them (a.rs is unchanged); the sweep resolves and deletes both: five tried.
        assert_eq!((run.stats.total, run.deleted, run.parked), (5, 4, 1), "{run:?}");
        assert_eq!(run.counts.pending_references, 0);
        let (_cold_dir, cold_store) = cold(&root);
        assert_eq!(snapshot(&store), snapshot(&cold_store));
    }

    #[test]
    fn rit_a_re_extracted_caller_has_its_references_pending_again_and_resolved_again() {
        let (root, store) = built("sync-repo-caller", &FILES);
        put(&root, "a.rs", &format!("// edited\n{A}"));
        let result = sync(&root, &store);
        assert_eq!(result.modified, ["a.rs"]);
        let ResolutionOutcome::Ran(run) = &result.extraction.resolution else {
            panic!("{:?}", result.extraction.resolution)
        };
        // Two calls and two full-binding imports resolve; the generic `crate` import reference is parked.
        assert_eq!((run.stats.total, run.deleted, run.parked), (5, 4, 1), "all references of a.rs tried: {run:?}");
        assert_eq!(store.edges_out_of(&[&a_id(&store)], &[EdgeKind::Calls]).unwrap().len(), 2);
        let (_cold_dir, cold_store) = cold(&root);
        assert_eq!(snapshot(&store), snapshot(&cold_store));
    }

    #[test]
    fn rit_with_resolution_off_the_synced_references_stay_pending() {
        let (root, store) = built("sync-repo-off", &FILES);
        put(&root, "a.rs", &format!("// edited\n{A}"));
        let options = IndexOptions { indexed_at: Some(1), resolve: false, ..IndexOptions::default() };
        let result = sync_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success && matches!(result.extraction.resolution, ResolutionOutcome::NotRun { .. }));
        assert_eq!(store.counts().unwrap().pending_references, 5, "two calls and three use-related references");
    }

    #[test]
    fn rit_never_parsed_sync_repo_retries_a_matching_parser_error() {
        let (root, store) = built("sync-repo-never-parsed", &[("a.rs", "pub fn a() {}\n")]);
        let before = mark_extraction_error(&store, "parser_error");
        let result = sync(&root, &store);
        let after = store.file_by_path("a.rs").unwrap().unwrap();
        assert!(after.node_count > 0, "parser_error row must be re-extracted");
        assert!(after.errors.as_ref().is_none_or(|errors| errors.iter().all(|e| e.code.as_deref() != Some("parser_error"))));
        assert!(!store.nodes_by_name("a").unwrap().is_empty());
        assert_eq!(result.modified, ["a.rs"]);
        assert_eq!((after.content_hash, after.size, after.modified_at), (before.content_hash, before.size, before.modified_at));
    }

    #[test]
    fn rit_never_parsed_sync_repo_does_not_retry_other_errors() {
        let (root, store) = built("sync-repo-other-error", &[("a.rs", "pub fn a() {}\n")]);
        let before = mark_extraction_error(&store, "syntax_error");
        let result = sync(&root, &store);
        assert_eq!(store.file_by_path("a.rs").unwrap().unwrap(), before);
        assert!(store.nodes_by_file("a.rs").unwrap().is_empty());
        assert!(result.modified.is_empty(), "{result:?}");
        assert_eq!(result.unchanged, 1);
    }

    #[test]
    fn rit_an_unchanged_tree_does_no_work() {
        let (root, store) = built("sync-repo-unchanged", &[("a.rs", "pub fn a() {}\n")]);
        let mut sink = RecordingSearchSink::default();
        let options = IndexOptions { indexed_at: Some(9), ..IndexOptions::default() };
        let result = sync_repo(&root, &store, &options, &mut sink, &mut |_| {}, None).unwrap();
        assert_eq!((result.unchanged, result.extraction.files_discovered), (1, 0));
        assert!(sink.calls.is_empty());
        assert_eq!(store.file_by_path("a.rs").unwrap().unwrap().indexed_at, 1);
    }

    #[test]
    fn rit_an_unchanged_tree_does_not_resolve_again() {
        let (root, store) = built("sync-repo-unchanged-resolve", &FILES);
        let before = snapshot(&store);
        let mut reports = Vec::new();
        let options = IndexOptions::default();
        let result = sync_repo(&root, &store, &options, &mut NoSearchSink, &mut |p| reports.push(p.phase), None).unwrap();
        let ResolutionOutcome::NotRun { reason } = &result.extraction.resolution else {
            panic!("resolution ran over an unchanged tree: {:?}", result.extraction.resolution)
        };
        assert!(reason.contains("nothing changed"), "{reason}");
        assert!(!reports.contains(&IndexPhase::Resolving));
        assert_eq!(snapshot(&store), before);
    }

    #[test]
    fn rit_scan_config_low_level_sync_repo_default_reads_no_ccting_json() {
        let (root, store) = built("sync-repo-scan-config", &FILES);
        std::fs::write(root.join(::source_files::PROJECT_CONFIG_FILENAME), r#"{"exclude":["b.rs"],"extensions":{".tmpl":"typescript",".rs":"python"}}"#).unwrap();
        put(&root, "page.tmpl", "export function page(): void {}\n");
        put(&root, "b.rs", "pub fn helper() {}\npub fn added() {}\n");
        let result = sync_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert!(result.removed.is_empty(), "the low-level default keeps the zero-config scope: {result:?}");
        assert!(store.file_by_path("b.rs").unwrap().is_some());
        assert!(store.file_by_path("page.tmpl").unwrap().is_none(), "no configured discovery overrides");
        assert_eq!(store.file_by_path("b.rs").unwrap().unwrap().language, ::shared::Language::Rust);
        assert!(!store.nodes_by_name("added").unwrap().is_empty());
    }

    #[test]
    fn rit_a_wiped_row_whose_hash_still_matches_is_healed_and_extracted_again() {
        let (root, store) = built("sync-repo-heal", &[("adapter.py", ADAPTER)]);
        let before = wipe(&store, "adapter.py");
        assert!(before.node_count > 0, "{before:?}");
        assert!(store.nodes_by_file("adapter.py").unwrap().is_empty());
        let result = sync(&root, &store);
        assert_eq!(result.added, ["adapter.py"], "the healed row is gone, so the file is new: {result:?}");
        assert_eq!(store.file_by_path("adapter.py").unwrap().unwrap().node_count, before.node_count);
        let names: Vec<String> = store.nodes_by_file("adapter.py").unwrap().into_iter().map(|n| n.name).collect();
        assert!(names.iter().any(|name| name == "target_fn"), "{names:?}");
    }

    #[test]
    fn rit_a_sync_cancelled_before_it_starts_still_heals_a_wiped_row() {
        let (root, store) = built("sync-repo-heal-cancelled", &[("adapter.py", ADAPTER)]);
        wipe(&store, "adapter.py");
        let cancel = AtomicBool::new(true);
        let options = IndexOptions::default();
        let result = sync_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, Some(&cancel)).unwrap();
        assert!(result.cancelled, "{result:?}");
        assert!(store.file_by_path("adapter.py").unwrap().is_none(), "the heal runs before the cancellation check");
    }

    #[test]
    fn rit_a_tracked_file_whose_size_and_mtime_match_its_record_is_not_read() {
        let (root, store) = built("sync-repo-prefilter", &[("a.rs", "pub fn a() {}\n")]);
        with_hash(&store, "a.rs", "not-the-content-hash");
        let result = sync(&root, &store);
        assert!(result.added.is_empty() && result.modified.is_empty(), "{result:?}");
        assert_eq!((result.unchanged, result.extraction.files_discovered), (1, 0));
        let record = store.file_by_path("a.rs").unwrap().unwrap();
        assert_eq!(record.content_hash, "not-the-content-hash", "skipped on its stat, never hashed or extracted");
    }

    #[test]
    fn rit_same_bytes_under_a_new_mtime_refresh_only_the_stat_and_the_next_sync_skips_the_file() {
        let (root, store) = built("sync-repo-restat", &[("a.rs", "pub fn a() {}\n")]);
        let old = store.file_by_path("a.rs").unwrap().unwrap();
        let moved = old.modified_at + 3_600_123;
        set_mtime(&root, "a.rs", moved);
        let options = IndexOptions { indexed_at: Some(9), ..IndexOptions::default() };
        let mut sink = RecordingSearchSink::default();
        let result = sync_repo(&root, &store, &options, &mut sink, &mut |_| {}, None).unwrap();
        assert!(result.success && result.added.is_empty() && result.modified.is_empty(), "{result:?}");
        assert_eq!((result.unchanged, result.extraction.files_discovered), (1, 0));
        assert!(!sink.calls.iter().any(|call| matches!(call, SinkCall::ReplaceFile { .. })), "{:?}", sink.calls);
        let refreshed = store.file_by_path("a.rs").unwrap().unwrap();
        assert_eq!(refreshed, FileRecord { modified_at: moved, indexed_at: 9, ..old }, "the stat and the sync's stamp move");

        with_hash(&store, "a.rs", "not-the-content-hash");
        let again = sync_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(again.added.is_empty() && again.modified.is_empty(), "the refreshed stat lets it skip: {again:?}");
        assert_eq!(again.unchanged, 1);
        assert_eq!(store.file_by_path("a.rs").unwrap().unwrap().content_hash, "not-the-content-hash");
    }

    #[test]
    fn rit_a_sync_cancelled_before_it_starts_does_not_refresh_a_stat() {
        let (root, store) = built("sync-repo-restat-cancelled", &[("a.rs", "pub fn a() {}\n")]);
        let old = store.file_by_path("a.rs").unwrap().unwrap();
        set_mtime(&root, "a.rs", old.modified_at + 3_600_000);
        let cancel = AtomicBool::new(true);
        let options = IndexOptions::default();
        let result = sync_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, Some(&cancel)).unwrap();
        assert!(result.cancelled && result.added.is_empty() && result.modified.is_empty(), "{result:?}");
        assert_eq!(store.file_by_path("a.rs").unwrap().unwrap(), old);
    }

    #[test]
    fn rit_a_stat_only_refresh_sends_search_no_file_and_stamps_the_content_revision() {
        let (root, store) = built("sync-repo-restat-search", &[("a.rs", "pub fn a() {}\n")]);
        let old = store.file_by_path("a.rs").unwrap().unwrap();
        set_mtime(&root, "a.rs", old.modified_at + 3_600_000);
        let before = store.revision().unwrap();
        let content = store.content_revision().unwrap();
        let mut sink = RecordingSearchSink { stamp: Some(before), ..RecordingSearchSink::default() };
        let result = sync_repo(&root, &store, &IndexOptions::default(), &mut sink, &mut |_| {}, None).unwrap();
        assert!(result.success && result.added.is_empty() && result.modified.is_empty(), "{result:?}");
        // The refresh set the mark and moved the store's revision, but a stat refresh moves no content revision; with
        // no file written or removed, the sidecar still gets an empty batch stamped at the content revision.
        assert!(store.revision().unwrap() > before, "the stat refresh committed a write");
        assert_eq!(store.content_revision().unwrap(), content, "a stat refresh is not content");
        assert_eq!(sink.calls, vec![SinkCall::Begin, SinkCall::Stamp { revision: content }, SinkCall::Commit]);
        assert_eq!(sink.stamp, Some(content));
    }

    #[test]
    fn rit_a_refresh_with_a_changed_file_stamps_the_content_revision() {
        let (root, store) =
            built("sync-repo-restat-and-edit", &[("a.rs", "pub fn a() {}\n"), ("b.rs", "pub fn b() {}\n")]);
        let old = store.file_by_path("a.rs").unwrap().unwrap();
        let moved = old.modified_at + 3_600_000;
        set_mtime(&root, "a.rs", moved);
        put(&root, "b.rs", "pub fn b() {}\npub fn b2() {}\n");
        let mut sink = RecordingSearchSink::default();
        let options = IndexOptions { indexed_at: Some(1), ..IndexOptions::default() };
        let result = sync_repo(&root, &store, &options, &mut sink, &mut |_| {}, None).unwrap();
        assert!(result.success && result.added.is_empty(), "{result:?}");
        assert_eq!(result.modified, ["b.rs"]);
        assert_eq!(result.unchanged, 1, "a.rs, refreshed");
        assert_eq!(store.file_by_path("a.rs").unwrap().unwrap(), FileRecord { modified_at: moved, ..old });
        let ids = store.nodes_by_file("b.rs").unwrap().into_iter().map(|n| n.id).collect::<Vec<_>>();
        let revision = store.content_revision().unwrap();
        assert_eq!(
            sink.calls,
            vec![
                SinkCall::Begin,
                SinkCall::ReplaceFile { path: "b.rs".into(), node_ids: ids },
                SinkCall::Stamp { revision },
                SinkCall::Commit,
            ],
            "the stamp is the content revision after every row write"
        );
    }
}

fn a_id(store: &Store) -> String {
    store.nodes_by_name("a").unwrap()[0].id.clone()
}
