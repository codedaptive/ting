//! A sync whose only change is `tsconfig.json` reopens the callers its path aliases bind: a TypeScript project whose
//! `@project/*` alias points at `packages/a`, cold-built, then synced with the alias moved to `packages/b`, rebinds
//! the unchanged caller's `info` call to `packages/b/logger.ts`. A change seen with resolution off waits for the next
//! resolving sync, and an edit outside `paths` (a `strict` flag) reopens nothing and runs no resolution.
//! The first sync stamps an unstamped store without reopening it; a moved config marks synthesis and reopens edges
//! before resolution. Joins a cold build (`built`), a sync (`sync_paths`), module config and the store.

use std::path::Path;

use ::index_build::engine_test_support::{built, put};
use ::index_engine::sync_paths;
use ::index_types::{IndexOptions, ResolutionOutcome};
use index_data::IndexPhase;
use ::index_search::NoSearchSink;
use ::index_sync::SyncResult;
use ::repo_state_git::git::temp_dir;
use ::resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;
use ::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};
use ::store_handle::Store;
use ::store_types::StoreBatch;
use ::watcher::ChangeSet;

const CONFIG_A: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/a/*"]}}}"#;
const CONFIG_B: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/b/*"]}}}"#;
const CONFIG_STRICT: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/a/*"]},"strict":true}}"#;
const LOGGER: &str = "export class Logger { info() {} }\n";

fn project(name: &str) -> (::repo_state_git::git::test_dir::TestDir, Store) {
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

mod snapshots;

pub(crate) fn cases(cases: &mut crate::Cases) {
    snapshots::cases(cases);
}
