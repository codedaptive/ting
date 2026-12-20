// codechi:test rit
use std::path::Path;

use ::repo_state::git::test_dir::TestDir;

use super::index_test_support::{empty_result, store_in, write};
use super::resolve_step::resolve_step;
use super::{index_repo, IndexOptions, IndexPhase, IndexProgress, IndexResult, ResolutionOutcome};
use ::shared::EdgeKind;
use ::store::Store;
use ::repo_state::git::temp_dir;
use crate::NoSearchSink;

/// A TypeScript project whose `run` calls `helper` through an import and calls `ghost`, which nothing defines,
/// built into a store with resolution off: its references are pending. Returns the root, the store and the build's
/// result.
fn unresolved(name: &str) -> (TestDir, Store, IndexResult) {
    let dir = temp_dir(name);
    let root = dir.join("project");
    write(&root, "a.ts", "import { helper } from './u';\nexport function run() {\n  helper();\n  ghost();\n}\n");
    write(&root, "u.ts", "export function helper() {}\n");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let options = IndexOptions { resolve: false, ..IndexOptions::default() };
    let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(store.counts().unwrap().pending_references >= 2, "{result:?}");
    (dir.subdir("project"), store, result)
}

fn step(store: &Store, root: &Path, options: &IndexOptions, result: &mut IndexResult) -> (ResolutionOutcome, Vec<IndexProgress>) {
    let mut reports = Vec::new();
    let outcome = resolve_step(store, root, options, result, &mut |p| reports.push(p.clone()), &|| false);
    (outcome, reports)
}

#[test]
fn turned_off_it_does_not_run_and_says_so() {
    let (dir, store) = store_in("resolve-step-off");
    let options = IndexOptions { resolve: false, ..IndexOptions::default() };
    let (outcome, reports) = step(&store, &dir, &options, &mut empty_result());
    let ResolutionOutcome::NotRun { reason } = outcome else {
        panic!("ran: {outcome:?}")
    };
    assert!(reason.contains("IndexOptions::resolve"), "{reason}");
    assert!(reports.is_empty());
}

#[test]
fn a_cancelled_build_does_not_resolve() {
    let (dir, store) = store_in("resolve-step-cancelled");
    let mut result = empty_result();
    result.cancelled = true;
    let (outcome, reports) = step(&store, &dir, &IndexOptions::default(), &mut result);
    assert_eq!(
        outcome,
        ResolutionOutcome::NotRun {
            reason: "the build was cancelled before resolution".into()
        }
    );
    assert!(reports.is_empty());
}

#[test]
fn rit_it_resolves_over_the_store_writes_the_edges_and_leaves_only_the_failures_parked() {
    let (root, store, mut result) = unresolved("resolve-step-ran");
    let edges_before = result.edges_created;
    let options = IndexOptions { resolve_batch: 1, ..IndexOptions::default() };
    let (outcome, reports) = step(&store, &root, &options, &mut result);
    let ResolutionOutcome::Ran(run) = outcome else {
        panic!("{outcome:?}")
    };
    assert_eq!(run.stats.total, result.references_stored);
    assert_eq!((run.deleted, run.parked), (run.stats.resolved, run.stats.unresolved));
    assert!(run.parked >= 1, "the call to ghost is parked: {run:?}");
    assert_eq!(run.counts.pending_references, 0);
    assert_eq!(result.edges_created, edges_before + run.edges);
    let run_fn = &store.nodes_by_name("run").unwrap()[0];
    let helper = &store.nodes_by_name("helper").unwrap()[0];
    let calls = store.edges_out(&run_fn.id, &[EdgeKind::Calls]).unwrap();
    assert!(calls.iter().any(|e| e.target == helper.id), "{calls:?}");
    // One report before the run, then one after each batch of one reference: the references tried so far.
    let currents: Vec<usize> = reports.iter().map(|p| p.current).collect();
    assert!(run.stats.total >= 2, "{run:?}");
    assert_eq!(currents, (0..=run.stats.total).collect::<Vec<_>>());
    assert!(reports.iter().all(|p| p.phase == IndexPhase::Resolving && p.total == result.references_stored));
}

#[test]
fn rit_a_store_error_is_a_failed_resolution_not_an_empty_one() {
    let (root, writer, mut result) = unresolved("resolve-step-fails");
    let pending = writer.counts().unwrap().pending_references;
    let reader = Store::open_reader(writer.path()).unwrap();
    let (outcome, _) = step(&reader, &root, &IndexOptions::default(), &mut result);
    let ResolutionOutcome::Failed { error } = outcome else {
        panic!("{outcome:?}")
    };
    assert!(error.contains("opened for reading"), "{error}");
    assert_eq!(writer.counts().unwrap().pending_references, pending, "nothing was resolved away");
}
