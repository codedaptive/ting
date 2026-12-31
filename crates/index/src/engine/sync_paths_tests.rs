// codechi:test rit
use super::engine_test_support::{built, put, wipe, with_hash};
use super::sync_repo_tests::mark_extraction_error;
use crate::sync_paths;
use ::watcher::ChangeSet;
use crate::IndexOptions;
use crate::RecordingSearchSink;
use crate::SinkCall;

fn files() -> [(&'static str, &'static str); 2] {
    [("a.rs", "pub fn a() {}\n"), ("b.rs", "pub fn b() {}\n")]
}

#[test]
fn rit_unread_judgments_are_reported_without_indexing_or_removing_paths() {
    let (root, store) = built("sync-paths-unread", &files());
    let changes = ChangeSet {
        added: vec!["new.rs".into()],
        changed: vec!["a.rs".into(), "new.rs".into()],
        removed: vec!["b.rs".into()],
        ..ChangeSet::default()
    };
    let (result, _) = super::sync_paths_judged_counted::sync_paths_judged_counted(
        &root, &store, &changes, &IndexOptions::default(), &|_, _| None,
        &mut RecordingSearchSink::default(), &mut |_| {}, None,
    ).unwrap();
    assert_eq!(result.not_read, ["a.rs", "b.rs", "new.rs"]);
    assert_eq!(result.files_checked, 0);
    assert!(result.added.is_empty());
    assert!(result.modified.is_empty());
    assert!(result.removed.is_empty());
    assert_eq!(result.unchanged, 0);
    assert!(store.file_by_path("a.rs").unwrap().is_some());
    assert!(store.file_by_path("b.rs").unwrap().is_some());
    assert!(store.file_by_path("new.rs").unwrap().is_none());
}

#[test]
fn rit_never_parsed_sync_paths_retries_a_matching_parser_error() {
    let (root, store) = built("sync-paths-never-parsed", &[("a.rs", "pub fn a() {}\n")]);
    let before = mark_extraction_error(&store, "parser_error");
    let changes = ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() };
    let result = sync_paths(&root, &store, &changes, &IndexOptions::default(), None, &mut RecordingSearchSink::default(), &mut |_| {}, None).unwrap();
    let after = store.file_by_path("a.rs").unwrap().unwrap();
    assert!(after.node_count > 0, "parser_error row must be re-extracted");
    assert!(after.errors.as_ref().is_none_or(|errors| errors.iter().all(|e| e.code.as_deref() != Some("parser_error"))));
    assert!(!store.nodes_by_name("a").unwrap().is_empty());
    assert_eq!(result.modified, ["a.rs"]);
    assert_eq!((after.content_hash, after.size, after.modified_at), (before.content_hash, before.size, before.modified_at));
}

#[test]
fn rit_only_the_named_files_that_changed_are_extracted_again() {
    let (root, store) = built("sync-paths", &files());
    put(&root, "b.rs", "pub fn b() {}\npub fn b2() {}\n");
    put(&root, "c.rs", "pub fn c() {}\n");
    let changes = ChangeSet { changed: vec!["a.rs".into(), "b.rs".into()], ..ChangeSet::default() };
    let options = IndexOptions { indexed_at: Some(2), ..IndexOptions::default() };
    let mut sink = RecordingSearchSink::default();
    let result = sync_paths(&root, &store, &changes, &options, None, &mut sink, &mut |_| {}, None).unwrap();
    assert_eq!((result.files_checked, result.unchanged), (2, 1));
    assert_eq!(result.modified, ["b.rs"]);
    assert!(result.added.is_empty(), "c.rs was not named");
    assert_eq!(store.file_by_path("a.rs").unwrap().unwrap().indexed_at, 1, "no work for the unchanged file");
    assert_eq!(store.file_by_path("b.rs").unwrap().unwrap().indexed_at, 2);
    assert!(store.file_by_path("c.rs").unwrap().is_none());
    assert_eq!(sink.calls.len(), 4, "begin, replace b.rs, stamp, commit: {:?}", sink.calls);
}

#[test]
fn rit_a_named_file_the_project_now_excludes_leaves_the_index() {
    let (root, store) = built("sync-paths-excluded", &files());
    let options = IndexOptions {
        scan: Some(::source_files::ScanConfig {
            exclude: vec!["b.rs".into()],
            ..::source_files::ScanConfig::default()
        }),
        ..IndexOptions::default()
    };
    let changes = ChangeSet { changed: vec!["b.rs".into()], ..ChangeSet::default() };
    let mut sink = RecordingSearchSink::default();
    let result = sync_paths(&root, &store, &changes, &options, None, &mut sink, &mut |_| {}, None).unwrap();
    assert_eq!(result.removed, ["b.rs"]);
    assert!(store.file_by_path("b.rs").unwrap().is_none());
    assert!(sink.calls.contains(&SinkCall::RemoveFile { path: "b.rs".into() }));
}

#[test]
fn rit_a_named_removal_and_a_path_never_indexed_are_settled_from_disk() {
    let (root, store) = built("sync-paths-removed", &files());
    put(&root, "a.rs", "");
    let changes = ChangeSet { removed: vec!["a.rs".into(), "never.rs".into()], ..ChangeSet::default() };
    let options = IndexOptions::default();
    let result = sync_paths(&root, &store, &changes, &options, None, &mut RecordingSearchSink::default(), &mut |_| {}, None)
        .unwrap();
    assert_eq!((result.removed.as_slice(), result.files_checked), (&["a.rs".to_string()][..], 2));
    assert!(store.file_by_path("a.rs").unwrap().is_none());
}

#[test]
fn rit_a_change_set_that_asks_for_a_rescan_reconciles_the_whole_tree() {
    let (root, store) = built("sync-paths-rescan", &files());
    put(&root, "c.rs", "pub fn c() {}\n");
    let changes = ChangeSet { full_rescan: true, ..ChangeSet::default() };
    let options = IndexOptions::default();
    let result = sync_paths(&root, &store, &changes, &options, None, &mut RecordingSearchSink::default(), &mut |_| {}, None)
        .unwrap();
    assert_eq!(result.added, ["c.rs"]);
    assert_eq!(result.files_checked, 3);
}

#[test]
fn rit_a_given_scope_is_the_one_the_named_paths_are_judged_by() {
    let (root, store) = built("sync-paths-given-scope", &files());
    let mut excluding = ::source_files::ScanConfig::default();
    excluding.exclude = vec!["b.rs".into()];
    let scope = ::source_files::build_scope_ignore(&root, &excluding, None);
    let changes = ChangeSet { changed: vec!["b.rs".into()], ..ChangeSet::default() };
    let options = IndexOptions::default();
    let mut sink = RecordingSearchSink::default();
    let result = sync_paths(&root, &store, &changes, &options, Some(&scope), &mut sink, &mut |_| {}, None).unwrap();
    assert_eq!(result.removed, ["b.rs"], "the given matcher excludes b.rs; options.scan alone would keep it");
}

#[test]
fn rit_scan_config_low_level_sync_paths_default_reads_no_ccting_json() {
    let (root, store) = built("sync-paths-scan-config", &files());
    std::fs::write(root.join(::source_files::PROJECT_CONFIG_FILENAME), r#"{"exclude":["b.rs"],"extensions":{".tmpl":"typescript",".rs":"python"}}"#).unwrap();
    put(&root, "b.rs", "pub fn b() {}\npub fn b2() {}\n");
    put(&root, "page.tmpl", "export function page(): void {}\n");
    let changes = ChangeSet {
        changed: vec!["b.rs".into(), "page.tmpl".into()],
        ..ChangeSet::default()
    };
    let mut sink = RecordingSearchSink::default();
    let result = sync_paths(&root, &store, &changes, &IndexOptions::default(), None, &mut sink, &mut |_| {}, None).unwrap();
    assert_eq!(result.modified, ["b.rs"], "{result:?}");
    assert!(result.removed.is_empty(), "the low-level default keeps the zero-config scope: {result:?}");
    assert!(!store.nodes_by_name("b2").unwrap().is_empty());
    assert!(store.file_by_path("page.tmpl").unwrap().is_none(), "no configured discovery overrides");
    assert_eq!(store.file_by_path("b.rs").unwrap().unwrap().language, ::shared::Language::Rust);
}

#[test]
fn rit_a_named_sync_leaves_a_wiped_row_alone() {
    let (root, store) = built("sync-paths-no-heal", &files());
    wipe(&store, "a.rs");
    let changes = ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() };
    let options = IndexOptions::default();
    let result = sync_paths(&root, &store, &changes, &options, None, &mut RecordingSearchSink::default(), &mut |_| {}, None)
        .unwrap();
    assert!(result.added.is_empty() && result.modified.is_empty(), "{result:?}");
    assert_eq!(store.file_by_path("a.rs").unwrap().unwrap().node_count, 0, "only a full reconcile heals");
    assert!(store.nodes_by_file("a.rs").unwrap().is_empty());
}

#[test]
fn rit_a_change_set_that_asks_for_a_rescan_heals_a_wiped_row() {
    let (root, store) = built("sync-paths-rescan-heal", &files());
    let before = wipe(&store, "a.rs");
    let changes = ChangeSet { full_rescan: true, ..ChangeSet::default() };
    let options = IndexOptions::default();
    let result = sync_paths(&root, &store, &changes, &options, None, &mut RecordingSearchSink::default(), &mut |_| {}, None)
        .unwrap();
    assert_eq!(result.added, ["a.rs"], "{result:?}");
    assert_eq!(store.file_by_path("a.rs").unwrap().unwrap().node_count, before.node_count);
    assert!(!store.nodes_by_name("a").unwrap().is_empty());
}

#[test]
fn rit_a_named_file_whose_size_and_mtime_match_its_record_is_not_read() {
    let (root, store) = built("sync-paths-prefilter", &files());
    with_hash(&store, "a.rs", "not-the-content-hash");
    let changes = ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() };
    let options = IndexOptions::default();
    let result = sync_paths(&root, &store, &changes, &options, None, &mut RecordingSearchSink::default(), &mut |_| {}, None)
        .unwrap();
    assert!(result.modified.is_empty(), "{result:?}");
    assert_eq!(result.unchanged, 1);
    assert_eq!(store.file_by_path("a.rs").unwrap().unwrap().content_hash, "not-the-content-hash");
}

mod integration {
    use super::super::engine_test_support::{built, hand_store, put};
    use ::watcher::ChangeSet;
    use crate::sync_paths;
    use crate::IndexOptions;
    use crate::RecordingSearchSink;

    #[test]
    fn rit_sync_segment_vocab_full_rescan_heals_unchanged_tree() {
        let (root, store) = built("segment-vocab-rescan", &[("a.rs", "pub fn alpha_one() {}\n")]);
        assert!(!store.nodes_by_name("alpha_one").unwrap().is_empty());
        store.clear_name_segment_vocab().unwrap();
        assert!(store.is_name_segment_vocab_empty().unwrap());
        let changes = ChangeSet { full_rescan: true, ..ChangeSet::default() };
        let result = sync_paths(&root, &store, &changes, &IndexOptions::default(), None, &mut RecordingSearchSink::default(), &mut |_| {}, None).unwrap();
        assert_eq!(result.unchanged, 1);
        assert!(!store.is_name_segment_vocab_empty().unwrap(), "full rescan must heal vocabulary from unchanged nodes");
    }

    #[test]
    fn rit_sync_segment_vocab_named_path_heals_unchanged_tree() {
        let (root, store) = built("segment-vocab-named", &[("a.rs", "pub fn alpha_one() {}\n")]);
        assert!(!store.nodes_by_name("alpha_one").unwrap().is_empty());
        store.clear_name_segment_vocab().unwrap();
        assert!(store.is_name_segment_vocab_empty().unwrap());
        let changes = ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() };
        let result = sync_paths(&root, &store, &changes, &IndexOptions::default(), None, &mut RecordingSearchSink::default(), &mut |_| {}, None).unwrap();
        assert_eq!(result.unchanged, 1);
        assert!(!store.is_name_segment_vocab_empty().unwrap(), "named sync must heal vocabulary from unchanged nodes");
    }

    #[test]
    fn rit_sync_segment_vocab_heals_before_writing_changed_file() {
        let (root, store) = built("segment-vocab-before-writes", &[
            ("a.rs", "pub fn alpha_one() {}\n"),
            ("b.rs", "pub fn beta_one() {}\n"),
        ]);
        assert!(!store.nodes_by_name("alpha_one").unwrap().is_empty());
        assert!(!store.nodes_by_name("beta_one").unwrap().is_empty());
        store.clear_name_segment_vocab().unwrap();
        assert!(store.is_name_segment_vocab_empty().unwrap());
        put(&root, "b.rs", "pub fn gamma_two() {}\n");
        let changes = ChangeSet { changed: vec!["b.rs".into()], ..ChangeSet::default() };
        let result = sync_paths(&root, &store, &changes, &IndexOptions::default(), None, &mut RecordingSearchSink::default(), &mut |_| {}, None).unwrap();
        assert_eq!(result.modified, ["b.rs"]);
        assert!(!store.nodes_by_name("gamma_two").unwrap().is_empty());
        assert!(!store.is_name_segment_vocab_empty().unwrap(), "changed node writes must populate the vocabulary");
        assert!(store.delete_file_rows("b.rs").unwrap() > 0);
        assert!(store.nodes_by_name("gamma_two").unwrap().is_empty());
        assert!(!store.nodes_by_name("alpha_one").unwrap().is_empty());
        store.prune_name_segment_vocab().unwrap();
        assert!(!store.is_name_segment_vocab_empty().unwrap(), "unchanged alpha_one must have been healed before gamma_two was written");
    }

    #[test]
    fn rit_sync_segment_vocab_empty_tree_succeeds() {
        let (root, store) = hand_store("segment-vocab-empty", &[], &[]);
        let project = root.join("project");
        std::fs::create_dir_all(&project).unwrap();
        assert!(store.all_files().unwrap().is_empty());
        assert!(store.is_name_segment_vocab_empty().unwrap());
        let result = sync_paths(&project, &store, &ChangeSet::default(), &IndexOptions::default(), None, &mut RecordingSearchSink::default(), &mut |_| {}, None).unwrap();
        assert!(result.success);
        assert_eq!(result.files_checked, 0);
        assert!(store.is_name_segment_vocab_empty().unwrap());
    }
}
