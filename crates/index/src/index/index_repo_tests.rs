// codechi:test rit
use super::index_test_support::write;
use ::repo_state::git::temp_dir;
use ::store::Store;

/// A folder outside git (discovery walks it), with a Rust module root, two good modules and an undeclared file the
/// kernel defers and the walker recovers. The root declares only the valid modules, so `a`'s cross-file import is a real Rust binding.
fn project(name: &str) -> (::repo_state::git::test_dir::TestDir, Store) {
    let dir = temp_dir(name);
    let root = dir.join("project");
    write(&root, "src/a.rs", "use crate::b::b;\npub fn a() { b(); }\n");
    write(&root, "src/lib.rs", "mod a;\nmod b;\n");
    write(&root, "src/b.rs", "pub fn b() {}\n");
    write(&root, "src/broken.rs", "fn broken( {\n");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    (dir.subdir("project"), store)
}

mod integration {
    use std::sync::atomic::AtomicBool;

    use super::super::{index_repo, IndexOptions, IndexPhase, IndexProgress, ResolutionOutcome};
    use super::*;
    use ::repo_state::git::fake_vcs::FakeVcs;
    use ::repo_state::Revision;
    use ::shared::{EdgeKind, NodeKind};
    use ::store::{IndexCompletion, StoreBatch};
    use crate::{NoSearchSink, RecordingSearchSink, SinkCall, INDEXED_AT_COMMIT_KEY, INDEX_STATE_KEY};

    #[test]
    fn rit_a_store_write_that_fails_ends_the_build_with_its_error() {
        let (root, writer) = project("index-repo-write-fails");
        let path = writer.path().to_path_buf();
        drop(writer);
        let reader = Store::open_reader(&path).unwrap();
        let outcome = index_repo(&root, &reader, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None);
        let store_error = "the index was opened for reading; writes need the builder";
        match outcome {
            Err(err) => assert_eq!(err.to_string(), store_error),
            Ok(result) => {
                assert!(!result.success, "a reader cannot be written: {result:?}");
                let ResolutionOutcome::Failed { error } = &result.resolution else {
                    panic!("the store's error is not carried: {:?}", result.resolution)
                };
                assert_eq!(error, store_error);
            }
        }
    }

    #[test]
    fn rit_builds_every_file_and_counts_each_outcome() {
        let (root, store) = project("index-repo-build");
        let options = IndexOptions {
            threads: 2,
            indexed_at: Some(42),
            ..IndexOptions::default()
        };
        let mut reports: Vec<IndexProgress> = Vec::new();
        let mut report = |p: &IndexProgress| reports.push(p.clone());
        let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut report, None).unwrap();
        assert!(result.success && !result.cancelled);
        assert_eq!(result.files_discovered, 4);
        assert_eq!(
            (result.files_indexed, result.files_errored, result.files_skipped),
            (4, 0, 0)
        );
        assert_eq!(result.errors.len(), 1);
        assert_eq!(result.errors[0].code.as_deref(), Some("parse_error"));
        let counts = store.counts().unwrap();
        assert_eq!(counts.files, 4, "the module root and recovered file are recorded too");
        assert_eq!(
            (counts.nodes, counts.edges),
            (result.nodes_created, result.edges_created)
        );
        let ResolutionOutcome::Ran(run) = &result.resolution else {
            panic!("resolution did not run: {:?}", result.resolution)
        };
        assert_eq!(run.stats.total, result.references_stored);
        assert_eq!(counts.pending_references, 0, "resolved rows are deleted, the rest parked");
        assert!(store.all_files().unwrap().iter().all(|f| f.indexed_at == 42));
        assert_eq!(reports.first().map(|p| p.phase), Some(IndexPhase::Scanning));
        let mut current = 0;
        let files: Vec<_> = reports.iter().filter_map(|p| {
            if p.phase != IndexPhase::Parsing || p.current <= current { return None; }
            current = p.current;
            p.current_file.clone()
        }).collect();
        assert_eq!(files, vec!["src/a.rs", "src/b.rs", "src/broken.rs", "src/lib.rs"], "discovery order");
        assert_eq!(
            reports
                .iter()
                .filter(|p| p.phase == IndexPhase::Storing && p.total > 0)
                .last()
                .map(|p| p.current),
            Some(4)
        );
    }

    #[test]
    fn rit_several_files_per_transaction_store_the_same_rows() {
        let (root, one_by_one) = project("index-repo-one");
        let (_batched_root, batched) = project("index-repo-batched");
        let single = IndexOptions {
            indexed_at: Some(7),
            ..IndexOptions::default()
        };
        let grouped = IndexOptions {
            indexed_at: Some(7),
            files_per_batch: 2,
            ..IndexOptions::default()
        };
        index_repo(&root, &one_by_one, &single, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        index_repo(&root, &batched, &grouped, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert_eq!(one_by_one.all_files().unwrap(), batched.all_files().unwrap());
        assert_eq!(
            one_by_one.nodes_by_file("src/a.rs").unwrap(),
            batched.nodes_by_file("src/a.rs").unwrap()
        );
    }

    #[test]
    fn rit_a_cancelled_build_stops_and_does_not_resolve() {
        let (root, store) = project("index-repo-cancel");
        let cancel = AtomicBool::new(true);
        let options = IndexOptions {
            threads: 1,
            window: 1,
            ..IndexOptions::default()
        };
        let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, Some(&cancel)).unwrap();
        assert!(result.cancelled && !result.success);
        assert_eq!(
            result.files_indexed + result.files_errored,
            1,
            "the file handed over is kept, no more"
        );
        assert_eq!(store.counts().unwrap().files, 0);
        let ResolutionOutcome::NotRun { reason } = result.resolution else {
            panic!("resolution ran")
        };
        assert!(reason.contains("cancelled"));
    }

    #[test]
    fn rit_resolution_links_the_call_across_files_and_turned_off_leaves_it_pending() {
        let (root, store) = project("index-repo-resolve");
        let result = index_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(matches!(result.resolution, ResolutionOutcome::Ran(_)), "{:?}", result.resolution);
        let a = &store.nodes_by_name("a").unwrap()[0];
        let b = &store.nodes_by_name("b").unwrap()[0];
        let calls = store.edges_out(&a.id, &[EdgeKind::Calls]).unwrap();
        assert!(calls.iter().any(|e| e.target == b.id), "{calls:?}");

        let (root, store) = project("index-repo-resolve-off");
        let options = IndexOptions { resolve: false, ..IndexOptions::default() };
        let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success && matches!(result.resolution, ResolutionOutcome::NotRun { .. }));
        assert_eq!(store.counts().unwrap().pending_references, result.references_stored);
    }

    #[test]
    fn rit_the_search_sidecar_is_rebuilt_once_from_every_stored_node() {
        let (root, store) = project("index-repo-search");
        let mut sink = RecordingSearchSink::default();
        let result = index_repo(&root, &store, &IndexOptions::default(), &mut sink, &mut |_| {}, None).unwrap();
        let mut stored = Vec::new();
        for file in store.all_files().unwrap() {
            stored.extend(store.nodes_by_file(&file.path).unwrap().into_iter().map(|n| n.id));
        }
        assert_eq!(stored.len(), result.nodes_created);
        stored.sort();
        let mut calls = sink.calls;
        if let Some(SinkCall::Rebuild { node_ids }) = calls.first_mut() {
            node_ids.sort();
        }
        let revision = store.content_revision().unwrap();
        assert_eq!(
            calls,
            vec![SinkCall::Rebuild { node_ids: stored }, SinkCall::Begin, SinkCall::Stamp { revision }, SinkCall::Commit]
        );
        assert!(result.warnings.is_empty());
    }

    #[test]
    fn rit_a_failing_sidecar_is_a_warning_and_the_build_still_succeeds() {
        let (root, store) = project("index-repo-search-fails");
        let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
        let result = index_repo(&root, &store, &IndexOptions::default(), &mut sink, &mut |_| {}, None).unwrap();
        assert!(result.success);
        assert_eq!(result.warnings.len(), 1, "{:?}", result.warnings);
    }

    #[test]
    fn rit_with_git_a_finished_build_stamps_head_and_a_cancelled_one_leaves_the_stamp_cleared() {
        let git = FakeVcs {
            revision: Box::new(|_| Ok(Revision("head1".into()))),
            dirty_paths: Box::new(|_| Ok(vec![])),
            ..FakeVcs::default()
        };
        let (root, store) = project("index-repo-git");
        let options = IndexOptions { git: Some(&git), ..IndexOptions::default() };
        index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some("head1"));

        let (root, store) = project("index-repo-git-cancelled");
        store.set_metadata(INDEXED_AT_COMMIT_KEY, "old", 1).unwrap();
        let cancel = AtomicBool::new(true);
        index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, Some(&cancel)).unwrap();
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some(""));
    }

    #[test]
    fn rit_scan_config_low_level_index_repo_default_reads_no_ccting_json() {
        let (root, writer) = project("index-repo-scan-config");
        write(&root, ::source_files::PROJECT_CONFIG_FILENAME, r#"{"exclude":["src/b.rs"],"extensions":{".tmpl":"typescript",".rs":"python"}}"#);
        write(&root, "page.tmpl", "export function page(): void {}\n");
        index_repo(&root, &writer, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(writer.file_by_path("src/b.rs").unwrap().is_some(), "the low-level default is the zero-config build");
        assert!(writer.file_by_path("page.tmpl").unwrap().is_none(), "no configured discovery overrides");
        assert_eq!(writer.file_by_path("src/b.rs").unwrap().unwrap().language, ::shared::Language::Rust);
    }

    fn segment_vocab_fixture(name: &str, existing_graph: bool) -> (::repo_state::git::test_dir::TestDir, Store) {
        let dir = temp_dir(name);
        let root = dir.join("project");
        write(&root, "alpha.rs", "pub fn alpha_one() {}\n");
        let store = Store::open_writer(&dir.join("index.db")).unwrap();
        let result = index_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success);
        let mut keep = store.nodes_by_name("alpha_one").unwrap().into_iter().next().unwrap();
        assert!(!store.is_name_segment_vocab_empty().unwrap());
        store.delete_file_rows("alpha.rs").unwrap();
        std::fs::remove_file(root.join("alpha.rs")).unwrap();
        assert_eq!(store.counts().unwrap().nodes, 0);
        assert!(store.nodes_by_name("alpha_one").unwrap().is_empty());
        assert!(!store.is_name_segment_vocab_empty().unwrap(), "file deletion leaves vocabulary rows behind");
        if existing_graph {
            keep.id = "keep-file".into();
            keep.name = "keep.rs".into();
            keep.qualified_name = "keep.rs".into();
            keep.file_path = "keep.rs".into();
            keep.kind = NodeKind::File;
            store.write_batch(&StoreBatch { nodes: &[keep], ..StoreBatch::default() }).unwrap();
            let nodes = store.nodes_by_file("keep.rs").unwrap();
            assert_eq!(nodes.len(), 1);
            assert_eq!(nodes[0].kind, NodeKind::File);
            assert_eq!(store.counts().unwrap().nodes, 1);
            assert!(!store.is_name_segment_vocab_empty().unwrap());
        }
        (dir.subdir("project"), store)
    }

    #[test]
    fn rit_segment_vocab_fresh_build_clears_stale_rows() {
        let (root, store) = segment_vocab_fixture("segment-vocab-fresh", false);
        let result = index_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success);
        assert_eq!(result.files_discovered, 0);
        assert!(store.is_name_segment_vocab_empty().unwrap(), "fresh build must clear stale segment vocabulary");
    }

    #[test]
    fn rit_segment_vocab_existing_success_prunes_stale_rows() {
        let (root, store) = segment_vocab_fixture("segment-vocab-prune", true);
        let result = index_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success);
        assert_eq!(result.files_discovered, 0);
        assert!(store.is_name_segment_vocab_empty().unwrap(), "successful existing build must prune stale segment vocabulary");
    }

    #[test]
    fn rit_segment_vocab_existing_cancelled_build_does_not_prune() {
        let (root, store) = segment_vocab_fixture("segment-vocab-cancel", true);
        let cancel = AtomicBool::new(true);
        let result = index_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, Some(&cancel)).unwrap();
        assert!(result.cancelled && !result.success);
        assert!(!store.is_name_segment_vocab_empty().unwrap(), "cancelled build must retain stale segment vocabulary");
    }

    #[test]
    fn rit_segment_vocab_existing_build_stamps_current_content_revision() {
        let (root, store) = segment_vocab_fixture("segment-vocab-stamp", true);
        let mut sink = RecordingSearchSink::default();
        let result = index_repo(&root, &store, &IndexOptions::default(), &mut sink, &mut |_| {}, None).unwrap();
        assert!(result.success);
        let stamps: Vec<_> = sink.calls.iter().filter_map(|call| match call {
            SinkCall::Stamp { revision } => Some(*revision),
            _ => None,
        }).collect();
        assert_eq!(stamps, vec![store.content_revision().unwrap()]);
    }

    #[test]
    fn rit_segment_vocab_fresh_build_refills_from_extracted_names() {
        let (root, store) = segment_vocab_fixture("segment-vocab-refill", false);
        write(&root, "beta.rs", "pub fn beta_two() {}\n");
        let result = index_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success);
        assert!(!store.nodes_by_name("beta_two").unwrap().is_empty());
        assert!(!store.is_name_segment_vocab_empty().unwrap(), "extraction must refill the cleared vocabulary");
    }

    #[test]
    fn rit_a_cancelled_build_does_not_finish_its_job() {
        // (row, cancelled, completion, write count, INDEX_STATE_KEY)
        let rows = [
            ("cancelled: not finished, the mark kept", true, IndexCompletion::Incomplete, 0, "failed"),
        ];
        for (i, (row, cancelled, completion, count, state)) in rows.into_iter().enumerate() {
            let (root, store) = project(&format!("index-repo-finish-{i}"));
            store.begin_index_job(1).unwrap();
            let cancel = AtomicBool::new(cancelled);
            index_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, Some(&cancel)).unwrap();
            assert_eq!((store.completion().unwrap(), store.write_count().unwrap()), (completion, count), "{row}");
            assert_eq!(store.metadata(INDEX_STATE_KEY).unwrap().as_deref(), Some(state), "{row}");
        }
    }

    #[test]
    fn rit_a_preset_flag_reports_kernel_cancelled_without_storing_the_file() {
        let dir = temp_dir("index-repo-preset-cancel");
        let root = dir.join("project");
        write(&root, "src/lib.rs", "pub fn greet() {}\n");
        let store = Store::open_writer(&dir.join("index.db")).unwrap();
        let root = dir.subdir("project");
        let cancel = AtomicBool::new(true);
        let options = IndexOptions { threads: 1, window: 1, ..IndexOptions::default() };
        let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, Some(&cancel)).unwrap();
        assert_eq!((result.files_indexed, result.files_errored), (0, 1), "the set flag reaches the file's extraction");
        assert!(result.errors.iter().any(|error| {
            error.file_path.as_deref() == Some("src/lib.rs") && error.code.as_deref() == Some("kernel_cancelled")
        }));
        assert!(store.file_by_path("src/lib.rs").unwrap().is_none());
    }
}
