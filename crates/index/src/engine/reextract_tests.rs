// codechi:test rit
use std::collections::HashSet;
use std::time::Instant;

use super::edit_scope::EditScope;
use super::engine_test_support::{built, empty_sync_result, put};
use super::reextract::reextract;
use super::sync_run::SyncRun;
use ::store::Store;
use crate::IndexOptions;
use crate::IndexPhase;
use crate::IndexProgress;

mod integration {
    use std::sync::atomic::AtomicBool;

    use super::*;

    #[test]
    fn rit_files_are_replaced_in_order_and_rust_defer_is_recovered() {
        let (root, store) = built("reextract", &[("a.rs", "pub fn a() {}\n"), ("b.rs", "pub fn b() {}\n")]);
        put(&root, "b.rs", "pub fn b() {}\npub fn b2() {}\n");
        put(&root, "broken.rs", "fn broken( {\n");
        let options = IndexOptions { files_per_batch: 2, threads: 2, ..IndexOptions::default() };
        let run =
            SyncRun { root: &root, store: &store, options: &options, indexed_at: 5, cancel: None, started: Instant::now() };
        let paths = ["b.rs".to_string(), "broken.rs".to_string()];
        let rewritten: HashSet<String> = paths.iter().cloned().collect();
        let edits = EditScope::new(&store, &rewritten).unwrap();
        let mut result = empty_sync_result(2);
        let mut reports: Vec<IndexProgress> = Vec::new();
        let mut report = |p: &IndexProgress| reports.push(p.clone());
        let written = reextract(&run, &paths, &edits, &mut result, &mut report, &[], &mut false).unwrap();
        assert_eq!(written, paths);
        assert!(result.failed.is_empty());
        assert_eq!((result.extraction.files_indexed, result.extraction.files_errored), (2, 0));
        assert_eq!(result.extraction.errors.iter().map(|e| e.code.as_deref()).collect::<Vec<_>>(), [Some("parse_error")]);
        assert_eq!(store.file_by_path("broken.rs").unwrap().unwrap().node_count, 1);
        assert!(result.nodes_removed >= 2, "b.rs's file and function nodes: {}", result.nodes_removed);
        let names: Vec<String> = store.nodes_by_file("b.rs").unwrap().into_iter().map(|n| n.name).collect();
        assert!(names.contains(&"b2".to_string()), "{names:?}");
        assert_eq!(store.file_by_path("b.rs").unwrap().unwrap().indexed_at, 5);
        let storing: Vec<usize> =
            reports.iter().filter(|p| p.phase == IndexPhase::Storing).map(|p| p.current).collect();
        assert_eq!(storing, [2], "one transaction for both files");
    }

    #[test]
    fn rit_a_batch_of_files_calling_each_other_is_never_seen_absent_and_keeps_no_edge_from_a_gone_node() {
        let (a, b) = ("pub fn a() {\n    b();\n}\n", "pub fn b() {\n    a();\n}\n");
        let (root, store) = built("reextract-pair", &[("a.rs", a), ("b.rs", b)]);
        assert!(store.counts().unwrap().edges > 0, "the cold build stored edges");
        let reader = Store::open_reader(&root.parent().unwrap().join("index.db")).unwrap();
        put(&root, "a.rs", &format!("// moved\n{a}"));
        put(&root, "b.rs", &format!("// moved\n{b}"));
        let options = IndexOptions { files_per_batch: 2, threads: 2, ..IndexOptions::default() };
        let run =
            SyncRun { root: &root, store: &store, options: &options, indexed_at: 5, cancel: None, started: Instant::now() };
        let paths = ["a.rs".to_string(), "b.rs".to_string()];
        let rewritten: HashSet<String> = paths.iter().cloned().collect();
        let edits = EditScope::new(&store, &rewritten).unwrap();
        let mut result = empty_sync_result(2);
        let mut absent = Vec::new();
        let mut look = |p: &IndexProgress| {
            let seen = reader.file_hashes().unwrap();
            let missing = paths.iter().filter(|path| !seen.iter().any(|(s, _)| s == *path));
            absent.extend(missing.map(|path| (p.phase, p.current, path.clone())));
        };
        reextract(&run, &paths, &edits, &mut result, &mut look, &[], &mut false).unwrap();
        assert!(absent.is_empty(), "a reader saw a file absent mid-replace: {absent:?}");
        let ids: Vec<String> = paths.iter().flat_map(|p| store.nodes_by_file(p).unwrap()).map(|n| n.id).collect();
        let id_refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        let known: HashSet<&str> = id_refs.iter().copied().collect();
        let dangling: Vec<_> =
            store.edges_into(&id_refs, &[]).unwrap().into_iter().filter(|e| !known.contains(e.source.as_str())).collect();
        assert!(dangling.is_empty(), "edges from the files' old nodes: {dangling:?}");
        assert_eq!(result.edges_reattached + result.references_resurrected, 0, "both callers are rewritten");
    }

    #[test]
    fn rit_scan_config_low_level_reextract_default_reads_no_ccting_json() {
        let (root, store) = built("reextract-scan-config", &[("a.rs", "pub fn a() {}\n"), ("b.rs", "pub fn b() {}\n")]);
        std::fs::write(root.join(::source_files::PROJECT_CONFIG_FILENAME), r#"{"exclude":["b.rs"],"extensions":{".rs":"python"}}"#).unwrap();
        put(&root, "b.rs", "pub fn b() {}\npub fn b2() {}\n");
        let options = IndexOptions::default();
        let run =
            SyncRun { root: &root, store: &store, options: &options, indexed_at: 5, cancel: None, started: Instant::now() };
        let paths = ["b.rs".to_string()];
        let rewritten: HashSet<String> = paths.iter().cloned().collect();
        let edits = EditScope::new(&store, &rewritten).unwrap();
        let mut result = empty_sync_result(1);
        let written = reextract(&run, &paths, &edits, &mut result, &mut |_| {}, &[], &mut false).unwrap();
        assert_eq!(written, paths);
        assert!(!store.nodes_by_name("b2").unwrap().is_empty(), "the zero-config reextract ignores the root's exclude");
        assert_eq!(store.file_by_path("b.rs").unwrap().unwrap().language, ::shared::Language::Rust);
    }

    #[test]
    fn rit_deferred_go_is_reported_as_failed_on_reextract() {
        let (root, store) = built("reextract-go-defer", &[("a.rs", "pub fn a() {}\n")]);
        put(&root, "broken.go", "func broken( {\n");
        let options = IndexOptions::default();
        let run = SyncRun { root: &root, store: &store, options: &options, indexed_at: 5, cancel: None, started: Instant::now() };
        let paths = ["broken.go".to_string()];
        let rewritten = paths.iter().cloned().collect();
        let edits = EditScope::new(&store, &rewritten).unwrap();
        let mut result = empty_sync_result(1);
        reextract(&run, &paths, &edits, &mut result, &mut |_| {}, &[], &mut false).unwrap();
        assert_eq!(result.failed, ["broken.go"]);
        assert_eq!((result.extraction.files_indexed, result.extraction.files_errored), (0, 1));
        assert_eq!(result.extraction.errors[0].code.as_deref(), Some("kernel_defer"));
        assert_eq!(store.file_by_path("broken.go").unwrap().unwrap().node_count, 0);
    }

    #[test]
    fn rit_a_flag_set_before_the_run_records_the_handed_over_file_failed_with_kernel_cancelled() {
        let (root, store) = built("reextract-preset-cancel", &[("a.rs", "pub fn a() {}\n")]);
        put(&root, "a.rs", "pub fn a() {}\npub fn a2() {}\n");
        let cancel = AtomicBool::new(true);
        let options = IndexOptions { threads: 1, window: 1, ..IndexOptions::default() };
        let run = SyncRun {
            root: &root,
            store: &store,
            options: &options,
            indexed_at: 5,
            cancel: Some(&cancel),
            started: Instant::now(),
        };
        let paths = ["a.rs".to_string()];
        let rewritten = paths.iter().cloned().collect();
        let edits = EditScope::new(&store, &rewritten).unwrap();
        let mut result = empty_sync_result(1);
        reextract(&run, &paths, &edits, &mut result, &mut |_| {}, &[], &mut false).unwrap();
        assert_eq!(result.failed, ["a.rs"]);
        let record = store.file_by_path("a.rs").unwrap().unwrap();
        let codes: Vec<Option<&str>> = record.errors.iter().flatten().map(|e| e.code.as_deref()).collect();
        assert_eq!(codes, [Some("kernel_cancelled")]);
        assert_eq!(record.node_count, 0);
    }
}
