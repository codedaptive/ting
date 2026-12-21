// codechi:test rit
//! A sync whose only change is `tsconfig.json` reopens the callers its path aliases bind: a TypeScript project whose
//! `@project/*` alias points at `packages/a`, cold-built, then synced with the alias moved to `packages/b`, rebinds
//! the unchanged caller's `info` call to `packages/b/logger.ts`. A change seen with resolution off waits for the next
//! resolving sync, and an edit outside `paths` (a `strict` flag) reopens nothing and runs no resolution.
//! The first sync stamps an unstamped store without reopening it; a moved config marks synthesis and reopens edges
//! before resolution. Joins a cold build (`built`), a sync (`sync_paths`), module config and the store.

use std::path::Path;

use ::index::engine::engine_test_support::{built, put};
use ::index::{sync_paths, IndexOptions, IndexPhase, NoSearchSink, ResolutionOutcome, SyncResult};
use ::repo_state::git::temp_dir;
use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
use ::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};
use ::store::{Store, StoreBatch};
use ::watcher::ChangeSet;

const CONFIG_A: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/a/*"]}}}"#;
const CONFIG_B: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/b/*"]}}}"#;
const CONFIG_STRICT: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/a/*"]},"strict":true}}"#;
const LOGGER: &str = "export class Logger { info() {} }\n";

fn project(name: &str) -> (::repo_state::git::test_dir::TestDir, Store) {
    built(name, &[
        ("package.json", "{}"),
        ("packages/a/package.json", r#"{"name":"a"}"#),
        ("packages/b/package.json", r#"{"name":"b"}"#),
        ("packages/a/logger.ts", LOGGER),
        ("packages/b/logger.ts", LOGGER),
        ("tsconfig.json", CONFIG_A),
        ("src/use.ts", "import { Logger } from '@project/logger';\nexport function run() {\n const logger = new Logger();\n logger.info();\n}\n"),
    ])
}

fn info_targets(store: &Store) -> Vec<(String, String)> {
    let callers: Vec<_> = store.nodes_by_file("src/use.ts").unwrap().into_iter()
        .filter(|node| node.name == "run").collect();
    assert_eq!(callers.len(), 1, "the unchanged caller must be indexed");
    store.edges_out_of(&[&callers[0].id], &[EdgeKind::Calls]).unwrap().into_iter()
        .filter_map(|edge| store.node_by_id(&edge.target).unwrap())
        .filter(|node| node.name == "info")
        .map(|node| (node.file_path, node.qualified_name))
        .collect()
}

fn sync_config(root: &Path, store: &Store) -> SyncResult {
    let changes = ChangeSet { changed: vec!["tsconfig.json".into()], ..ChangeSet::default() };
    sync_paths(root, store, &changes, &IndexOptions::default(), None, &mut NoSearchSink, &mut |_| {}, None).unwrap()
}

fn hand_node(id: &str, file: &str) -> Node {
    Node {
        id: id.into(), kind: NodeKind::Function, name: id.into(), qualified_name: id.into(),
        file_path: file.into(), language: Language::Rust, start_line: 1, end_line: 1,
        start_column: 0, end_column: 1, docstring: None, signature: None, visibility: None,
        is_exported: None, is_async: None, is_static: None, is_abstract: None, decorators: None,
        type_parameters: None, return_type: None, updated_at: 0,
    }
}

#[test]
fn rit_first_sync_records_a_snapshot_and_reopens_nothing() {
    let root = temp_dir("config-first-sync-public");
    let store = Store::open_writer(&root.join("index.db")).unwrap();
    let nodes = [hand_node("a", "a.rs"), hand_node("b", "b.rs")];
    let metadata = serde_json::json!({"refName": "b", "refKind": "calls"}).as_object().unwrap().clone();
    let edges = [Edge { source: "a".into(), target: "b".into(), kind: EdgeKind::Calls,
        metadata: Some(metadata), line: Some(1), column: Some(0), provenance: None }];
    store.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, ..StoreBatch::default() }).unwrap();
    put(&root, "tsconfig.json", CONFIG_A);
    assert_eq!(store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap(), None);
    let before = store.counts().unwrap();
    assert_eq!(before.edges, 1);
    assert_eq!(before.pending_references, 0);
    let result = sync_paths(&root, &store, &ChangeSet::default(), &IndexOptions::default(), None,
        &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success);
    assert!(matches!(result.extraction.resolution, ResolutionOutcome::NotRun { .. }), "{:?}", result.extraction.resolution);
    let snapshot: serde_json::Value = serde_json::from_str(&store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().unwrap()).unwrap();
    assert!(snapshot["tsconfig.json"].as_str().is_some_and(|value| value != "absent"));
    assert_ne!(store.metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref(), Some("1"));
    let after = store.counts().unwrap();
    assert_eq!(after.edges, before.edges);
    assert_eq!(after.pending_references, 0);
}

#[test]
fn rit_a_moved_config_reopens_the_language_and_marks_synthesis() {
    let (root, store) = project("config-step-reopen-public");
    assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
    let before = store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().unwrap();
    put(&root, "tsconfig.json", CONFIG_B);
    let mut observed = None;
    let result = sync_paths(&root, &store, &ChangeSet::default(), &IndexOptions::default(), None,
        &mut NoSearchSink, &mut |progress| {
            if progress.phase == IndexPhase::Resolving && observed.is_none() {
                observed = Some((store.metadata(SYNTHESIS_PENDING_KEY).unwrap(),
                    store.counts().unwrap().pending_references, info_targets(&store),
                    store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().unwrap()));
            }
        }, None).unwrap();
    assert!(result.success);
    let (pending, references, targets, snapshot) = observed.expect("resolution progress must fire");
    assert_eq!(pending.as_deref(), Some("1"));
    assert!(references > 0);
    assert!(targets.is_empty());
    let finished = store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().unwrap();
    assert_eq!(snapshot, finished);
    assert_ne!(finished, before);
}

#[test]
fn zit_freshness_u1b_interrupted_config_sync_reopens_and_resolves_on_retry() {
    let (root, store) = project("config-interrupted-retry");
    assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
    put(&root, "tsconfig.json", CONFIG_B);
    let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        sync_paths(&root, &store, &ChangeSet::default(), &IndexOptions::default(), None,
            &mut NoSearchSink, &mut |progress| {
                if progress.phase == IndexPhase::Resolving {
                    panic!("stop before resolution");
                }
            }, None).unwrap();
    }));
    assert!(stopped.is_err(), "resolution progress must fire");
    let result = sync_config(&root, &store);
    assert!(matches!(result.extraction.resolution, ResolutionOutcome::Ran(_)), "{:?}", result.extraction.resolution);
    assert_eq!(info_targets(&store), [("packages/b/logger.ts".into(), "Logger::info".into())]);
}

#[test]
fn rit_config_only_sync_reopens_alias_callers() {
    let (root, store) = project("config-only-alias");
    assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
    put(&root, "tsconfig.json", CONFIG_B);
    let result = sync_config(&root, &store);
    assert_eq!(info_targets(&store), [("packages/b/logger.ts".into(), "Logger::info".into())]);
    assert!(matches!(result.extraction.resolution, ResolutionOutcome::Ran(_)), "{:?}", result.extraction.resolution);
}

#[test]
fn rit_a_config_change_seen_with_resolution_off_waits_for_a_resolving_sync() {
    let (root, store) = project("config-resolve-off");
    assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
    put(&root, "tsconfig.json", CONFIG_B);
    let changes = ChangeSet { changed: vec!["tsconfig.json".into()], ..ChangeSet::default() };
    let options = IndexOptions { resolve: false, ..IndexOptions::default() };
    let result = sync_paths(&root, &store, &changes, &options, None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success);
    assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
    let result = sync_config(&root, &store);
    assert_eq!(info_targets(&store), [("packages/b/logger.ts".into(), "Logger::info".into())]);
    assert!(matches!(result.extraction.resolution, ResolutionOutcome::Ran(_)), "{:?}", result.extraction.resolution);
}

#[test]
fn rit_config_edit_outside_paths_reopens_nothing() {
    let (root, store) = project("config-only-strict");
    assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
    put(&root, "tsconfig.json", CONFIG_STRICT);
    let result = sync_config(&root, &store);
    assert!(matches!(result.extraction.resolution, ResolutionOutcome::NotRun { .. }), "{:?}", result.extraction.resolution);
    assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
}
