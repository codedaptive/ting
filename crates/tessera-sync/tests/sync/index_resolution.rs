//! Resolution in a cold build and in a sync, over the store: a small Swift and TypeScript repository is cold-built,
//! its calls and type references read back as edges by name, only the failures left as (parked) references; one
//! file is edited and synced, and the store equals a cold build of the final tree, edges included; a cold build
//! reports its resolution after each batch, and with the default batch at least every 100 references tried; a
//! cold build of a Swift tree in batches of 100 spanning each pass stores the same graph as one batch.

use std::path::Path;

use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::ReferenceKind;
use ::shared_model::UnresolvedReference;
use ::store_handle::Store;
use ::index_build::index_repo;
use ::index_engine::sync_repo;
use ::index_types::IndexOptions;
use index_data::IndexPhase;
use index_data::IndexProgress;
use ::index_search::NoSearchSink;
use ::index_types::ResolutionOutcome;

use crate::support::{temp_tree, write};

const SWIFT: &str = "class Repo {\n    func save() {}\n}\n\nfunc persist() {}\n\n\
func load(repo: Repo) {\n    persist()\n    vanish()\n}\n";
const UTIL: &str = "export function helper(): number {\n  return 1;\n}\n\nexport class Widget {}\n";
const APP: &str = "import { helper, Widget } from './util';\n\n\
export function render(w: Widget): number {\n  ghost();\n  return helper();\n}\n";

fn repository(root: &Path) {
    write(root, "Sources/App/Repo.swift", SWIFT);
    write(root, "web/util.ts", UTIL);
    write(root, "web/app.ts", APP);
}

fn options() -> IndexOptions<'static> {
    IndexOptions { indexed_at: Some(1_000), threads: 2, resolve_batch: 2, ..IndexOptions::default() }
}

fn build(root: &Path, db: &Path) -> Store {
    let store = Store::open_writer(db).unwrap();
    let result = index_repo(root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success && matches!(result.resolution, ResolutionOutcome::Ran(_)), "{result:?}");
    store
}

/// The id of the one node called `name`.
fn id(store: &Store, name: &str) -> String {
    let nodes = store.nodes_by_name(name).unwrap();
    assert_eq!(nodes.len(), 1, "{name}: {nodes:?}");
    nodes[0].id.clone()
}

/// The names of the targets of `from`'s edges of `kind`, sorted.
fn targets(store: &Store, from: &str, kind: EdgeKind) -> Vec<String> {
    let edges = store.edges_out(&id(store, from), &[kind]).unwrap();
    let mut names: Vec<String> =
        edges.iter().map(|e| store.node_by_id(&e.target).unwrap().unwrap().name).collect();
    names.sort();
    names
}

/// The names of the nodes with an edge of `kind` into `to` (its callers, for `calls`), sorted.
fn sources(store: &Store, to: &str, kind: EdgeKind) -> Vec<String> {
    let edges = store.edges_in(&id(store, to), &[kind]).unwrap();
    let mut names: Vec<String> =
        edges.iter().map(|e| store.node_by_id(&e.source).unwrap().unwrap().name).collect();
    names.sort();
    names
}

/// Every file record, node and edge, and every reference row left, as sorted lines.
fn snapshot(store: &Store) -> Vec<String> {
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        rows.push(format!("{file:?}"));
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
        rows.extend(store.edges_out_of(&ids, &[]).unwrap().iter().map(|e| format!("{e:?}")));
        for node in &nodes {
            let calls = store.references_from(&node.id, &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap();
            rows.extend(calls.iter().map(|r| format!("{} {} {:?} {:?}", r.from_node_id, r.reference_name, r.file_path, r.language)));
        }
        rows.extend(nodes.iter().map(|n| format!("{n:?}")));
    }
    rows.sort();
    rows
}

/// The calls left as reference rows from `from`: with nothing pending, the parked failures.
fn parked_calls(store: &Store, from: &str) -> Vec<(String, Option<String>, Option<Language>)> {
    let rows = store.references_from(&id(store, from), &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap();
    rows.into_iter().map(|r| (r.reference_name, r.file_path, r.language)).collect()
}

/// `files` TypeScript files, each declaring `target<i>` and a `caller<i>` that calls it `calls` times, one call a
/// line: `files * calls` call references, all in the non-prerequisite pass and cheap to resolve.
fn many_calls(root: &Path, files: usize, calls: usize) {
    for i in 0..files {
        let body = format!("  target{i}();\n").repeat(calls);
        let source = format!("export function target{i}(): void {{}}\n\nexport function caller{i}(): void {{\n{body}}}\n");
        write(root, &format!("web/calls{i}.ts"), &source);
    }
}

mod swift;
use swift::*;

#[path = "index_parallel_p3/mod.rs"]
pub(crate) mod parallel_p3;

mod resolution;

pub(crate) fn cases(cases: &mut crate::Cases) {
    resolution::cases(cases);
}
