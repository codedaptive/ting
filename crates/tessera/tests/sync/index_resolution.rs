// codechi:test rit
//! Resolution in a cold build and in a sync, over the store: a small Swift and TypeScript repository is cold-built,
//! its calls and type references read back as edges by name, only the failures left as (parked) references; one
//! file is edited and synced, and the store equals a cold build of the final tree, edges included; a cold build
//! reports its resolution after each batch, and with the default batch at least every 100 references tried; a
//! cold build of a Swift tree in batches of 100 spanning each pass stores the same graph as one batch.

use std::path::Path;

use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;
use ::store::Store;
use ::index::index_repo;
use ::index::sync_repo;
use ::index::IndexOptions;
use ::index::IndexPhase;
use ::index::IndexProgress;
use ::index::NoSearchSink;
use ::index::ResolutionOutcome;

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

#[test]
fn rit_a_cold_build_resolves_calls_and_type_references_and_parks_only_the_failures() {
    let tree = temp_tree("index-resolution");
    let root = tree.root.join("repo");
    repository(&root);
    let store = build(&root, &tree.root.join("index.db"));

    assert_eq!(targets(&store, "load", EdgeKind::Calls), ["persist"]);
    assert_eq!(sources(&store, "persist", EdgeKind::Calls), ["load"]);
    assert_eq!(targets(&store, "render", EdgeKind::Calls), ["helper"], "through the import");
    assert_eq!(sources(&store, "helper", EdgeKind::Calls), ["render"]);
    assert_eq!(targets(&store, "render", EdgeKind::References), ["Widget"], "the parameter's type");
    assert_eq!(store.counts().unwrap().pending_references, 0);
    let swift = Some("Sources/App/Repo.swift".to_string());
    assert_eq!(parked_calls(&store, "load"), [("vanish".to_string(), swift, Some(Language::Swift))]);
    let ts = Some("web/app.ts".to_string());
    assert_eq!(parked_calls(&store, "render"), [("ghost".to_string(), ts, Some(Language::Typescript))]);
}

#[test]
fn rit_an_edit_one_file_sync_stores_what_a_cold_build_of_the_final_tree_does() {
    let tree = temp_tree("index-resolution-sync");
    let root = tree.root.join("repo");
    repository(&root);
    let store = build(&root, &tree.root.join("index.db"));
    // `render` moves down two lines and calls `helper` twice; `ghost` stays a failure.
    write(&root, "web/app.ts", &format!("// edited\n\n{}", APP.replace("return helper();", "helper();\n  return helper();")));
    let result = sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(result.modified, ["web/app.ts"]);
    let ResolutionOutcome::Ran(run) = &result.extraction.resolution else {
        panic!("{:?}", result.extraction.resolution)
    };
    assert_eq!(run.counts.pending_references, 0, "{run:?}");

    let cold = build(&root, &tree.root.join("cold.db"));
    assert_eq!(snapshot(&store), snapshot(&cold));
    assert_eq!(store.counts().unwrap(), cold.counts().unwrap());
    assert_eq!(targets(&store, "render", EdgeKind::Calls), ["helper", "helper"]);
    assert_eq!(targets(&store, "load", EdgeKind::Calls), ["persist"]);
}

#[test]
fn rit_a_cold_build_reports_its_resolution_batch_by_batch() {
    let tree = temp_tree("index-resolution-progress");
    let root = tree.root.join("repo");
    repository(&root);
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let mut resolving = Vec::new();
    let mut progress = |p: &IndexProgress| {
        if p.phase == IndexPhase::Resolving {
            resolving.push((p.current, p.total));
        }
    };
    let result = index_repo(&root, &store, &options(), &mut NoSearchSink, &mut progress, None).unwrap();
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("{:?}", result.resolution)
    };
    // `resolve_batch` 2: one report before the run, then one after each batch, more than the start and the end.
    assert!(resolving.len() > 2, "{resolving:?}");
    assert_eq!(resolving.first(), Some(&(0, result.references_stored)));
    assert_eq!(resolving.last().map(|r| r.0), Some(run.stats.total));
    assert!(resolving.windows(2).all(|w| w[0].0 < w[1].0), "the count only grows: {resolving:?}");
    assert!(resolving.iter().all(|r| r.1 == result.references_stored));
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

#[test]
fn rit_a_default_cold_build_reports_resolution_at_least_every_100_references() {
    const MAX_GAP: usize = 100;
    let tree = temp_tree("index-resolution-default-batch");
    let root = tree.root.join("repo");
    many_calls(&root, 4, 400);
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let mut resolving = Vec::new();
    let mut progress = |p: &IndexProgress| {
        if p.phase == IndexPhase::Resolving {
            resolving.push(p.current);
        }
    };
    let options = IndexOptions { indexed_at: Some(1_000), threads: 2, ..IndexOptions::default() };
    let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut progress, None).unwrap();
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("{:?}", result.resolution)
    };
    assert!(run.stats.total >= 1_600, "the fixture's calls were all tried: {run:?}");
    assert_eq!(resolving.first(), Some(&0), "{resolving:?}");
    assert!(
        resolving.windows(2).all(|w| w[1] <= w[0] + MAX_GAP),
        "a Resolving report at least every {MAX_GAP} references tried: {resolving:?}"
    );
    assert_eq!(resolving.last(), Some(&run.stats.total), "{resolving:?}");
}

/// `files` Swift files. File `i` declares a protocol `Proto<i>`, a `Base<i>` conforming to a protocol, with an
/// instance method and a static factory, a `Child<i>` that extends a base and conforms to two protocols, each
/// declared elsewhere in the tree, and a free
/// function `helper<i>`. `Child<i>.run<i>` calls an inherited method (a supertype read), a method on a typed
/// receiver, a `Type.member` that resolves, a `Type.member` that does not (a `references` edge from the failure), a
/// free function and a name nothing declares, each declared in another file, so related references fall into
/// different batches of 100.
fn swift_hierarchy(root: &Path, files: usize) {
    for i in 0..files {
        let (j, k, m) = ((i + files / 2) % files, (i + 7) % files, (i + 13) % files);
        let source = format!(
            "import Foundation\n\n\
             protocol Proto{i} {{\n    func act{i}()\n}}\n\n\
             class Base{i}: Proto{m} {{\n    func act{m}() {{}}\n    func base{i}() {{}}\n    \
             static func make{i}() -> Base{i} {{ Base{i}() }}\n}}\n\n\
             class Child{i}: Base{j}, Proto{k}, Proto{j} {{\n    func act{k}() {{}}\n\n    \
             func run{i}(other: Base{m}) {{\n        base{j}()\n        other.base{m}()\n        \
             _ = Base{m}.make{m}()\n        Base{k}.missing{i}()\n        helper{m}()\n        vanish{i}()\n    }}\n}}\n\n\
             func helper{i}() {{}}\n"
        );
        write(root, &format!("Sources/App/Mod{i:03}.swift"), &source);
    }
}

/// Every reference row left (pending or parked), all kinds, every field but the row id, as sorted lines.
fn references_left(store: &Store) -> Vec<String> {
    let mut kinds: Vec<ReferenceKind> = EdgeKind::ALL.iter().map(|k| ReferenceKind::Edge(*k)).collect();
    kinds.push(ReferenceKind::FunctionRef);
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        for node in store.nodes_by_file(&file.path).unwrap() {
            for r in store.references_from(&node.id, &kinds).unwrap() {
                rows.push(format!("{:?}", UnresolvedReference { row_id: None, ..r }));
            }
        }
    }
    rows.sort();
    rows
}

/// Cold-builds `root` into `db` with `resolve_batch`: the store, references stored and tried, and `Resolving` reports.
fn build_swift(root: &Path, db: &Path, resolve_batch: usize) -> (Store, usize, usize, Vec<usize>) {
    let store = Store::open_writer(db).unwrap();
    let mut resolving = Vec::new();
    let mut progress = |p: &IndexProgress| {
        if p.phase == IndexPhase::Resolving {
            resolving.push(p.current);
        }
    };
    let options = IndexOptions { indexed_at: Some(1_000), threads: 2, resolve_batch, ..IndexOptions::default() };
    let result = index_repo(root, &store, &options, &mut NoSearchSink, &mut progress, None).unwrap();
    assert!(result.success, "{result:?}");
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("{:?}", result.resolution)
    };
    (store, result.references_stored, run.stats.total, resolving)
}

#[test]
fn rit_a_cold_build_of_swift_in_batches_of_100_resolves_the_same_graph_as_one_batch() {
    let tree = temp_tree("index-resolution-swift-batches");
    let root = tree.root.join("repo");
    swift_hierarchy(&root, 60);
    let pending = Store::open_writer(&tree.root.join("pending.db")).unwrap();
    let options = IndexOptions { indexed_at: Some(1_000), threads: 2, resolve: false, ..IndexOptions::default() };
    let result = index_repo(&root, &pending, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    let prerequisites = pending.pending_references_after(0, 1_000_000, Some(true)).unwrap().len();
    let other = pending.pending_references_after(0, 1_000_000, Some(false)).unwrap().len();
    assert!(prerequisites > 200 && other > 200, "both passes cross the boundary: {prerequisites} {other}");

    let (one, one_stored, _, _) = build_swift(&root, &tree.root.join("one.db"), 1_000_000);
    let (batched, stored, total, reports) = build_swift(&root, &tree.root.join("batched.db"), 100);
    assert_eq!(stored, one_stored);
    assert_eq!(reports.first(), Some(&0), "{reports:?}");
    assert!(reports.windows(2).all(|w| w[0] <= w[1]), "{reports:?}");
    assert_eq!(reports.last(), Some(&total), "{reports:?}");
    let first_pass = reports.iter().filter(|&&c| c > 0 && c <= prerequisites).count();
    let second_pass = reports.iter().filter(|&&c| c > prerequisites).count();
    assert!(first_pass > 2 && second_pass > 2, "batches a pass {first_pass} {second_pass}: {reports:?}");

    let (graph, one_graph) = (snapshot(&batched), snapshot(&one));
    let differing: Vec<_> = graph.iter().zip(&one_graph).filter(|(a, b)| a != b).take(5).collect();
    assert!(graph.len() == one_graph.len() && differing.is_empty(), "first differing rows: {differing:?}");
    assert_eq!(references_left(&batched), references_left(&one));
    assert_eq!(batched.counts().unwrap(), one.counts().unwrap(), "references stored {stored}");
}

#[path = "index_parallel_p3/mod.rs"]
mod parallel_p3;
