//! Helpers for cold builds with parallel or sequential resolution: a call-heavy `fixture`, the build `options`, and
//! `build`. Compiled only by the validation group, by path from `validation/main.rs`, for its
//! `index_parallel_resolution` and `sync::index_parallel_p3_progress`.

use std::path::Path;

use ::index::{index_repo, IndexOptions, NoSearchSink, ResolutionOutcome};
use index_data::{IndexPhase, IndexProgress};
use ::store_handle::Store;

use crate::support::write;

const CALLS_PER_FILE: usize = 200;

pub(super) fn fixture(root: &Path, files: usize) {
    for i in 0..files {
        let target = (i + 1) % files;
        let calls = format!("  target{target}();\n").repeat(CALLS_PER_FILE);
        let source = format!(
            "import {{ target{target} }} from './calls{target}';\n\
             export function target{i}(): void {{}}\n\
             export function caller{i}(): void {{\n{calls}}}\n"
        );
        write(root, &format!("web/calls{i}.ts"), &source);
    }
}

pub(super) fn options(parallel: bool) -> IndexOptions<'static> {
    IndexOptions {
        indexed_at: Some(1_000),
        threads: 2,
        resolve_batch: 5_000,
        parallel_resolve: parallel,
        resolve_workers: Some(4),
        ..IndexOptions::default()
    }
}

pub(super) fn build(root: &Path, db: &Path, parallel: bool) -> (Store, usize, usize, usize, Vec<usize>) {
    let store = Store::open_writer(db).unwrap();
    let mut reports = Vec::new();
    let mut progress = |p: &IndexProgress| {
        if p.phase == IndexPhase::Resolving {
            reports.push(p.current);
        }
    };
    let result = index_repo(root, &store, &options(parallel), &mut NoSearchSink, &mut progress, None).unwrap();
    assert!(result.success, "{result:?}");
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("resolution did not run: {:?}", result.resolution)
    };
    (store, result.references_stored, run.stats.total, run.edges, reports)
}
