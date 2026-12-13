//! `resolve_scoped_step`: the resolution step over every pending reference or only some files' ones, or why it did
//! not run.

use std::path::Path;
use std::time::Instant;

use index_types::elapsed_ms;
use crate::resolve_step::DEFAULT_RESOLVE_BATCH;
use crate::parallel_resolve_for::parallel_resolve_for;
use index_types::{IndexOptions, IndexResult, ResolutionOutcome};
use index_data::{IndexPhase, IndexProgress};
use index_pool::read_pool_machine;
use ::resolve_store_driver::resolve_store_references_in_files_with_progress;
use ::resolve_store_parallel::resolve_store_references_parallel;
use ::resolve_store_driver::resolve_store_references_with_progress;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base_store::StoreContext;
use ::store::Store;

/// Resolves the pending references in `store` when the build was not cancelled and `options.resolve` is set: with
/// `files`, only those whose file is one of them (`resolve_store_references_in_files_with_progress`, sequential;
/// empty `files` tries nothing and `Ran`), otherwise every one. A whole-store run goes to
/// `resolve_store_references_parallel` when `parallel_resolve_for` gives it a pool size (from
/// `options.parallel_resolve` and `options.resolve_workers` and, when the count is automatic, the machine and the
/// store file's size); that driver resolves sequentially until its pool starts, which it may never do. Otherwise it
/// runs `resolve_store_references_with_progress`. Either runs over a fresh `StoreContext` on `store` and `root`,
/// with a fresh `JsImportResolver` as the import strategy (the ES
/// family's; it reads the project's aliases and workspace packages through the context on first use, and its
/// caches hold for this one run). The edges written are added to `result.edges_created` and the time is
/// `result.timings.resolve_ms`. Otherwise says why it did not run.
///
/// A store error, returned by the driver or kept by the sequential drivers' context after the run (`errors.take()`), is
/// `ResolutionOutcome::Failed`: never an empty `Ran`. `progress` gets a `Resolving` report before the run (0) and
/// one for each report the driver makes (at least every 100 references tried inside a batch, and after each batch
/// it persists), with the references tried so far in the run, out of `result.references_stored`; a run stopped by
/// a store error keeps the reports made before it. A sync
/// passes its re-extraction's result, so a run over every pending reference can pass that total, and a sync's
/// sweep (`sweep_step`) reports again from 0 against the same total.
pub fn resolve_scoped_step(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
    files: Option<&[String]>,
) -> ResolutionOutcome {
    if result.cancelled || !options.resolve {
        let reason = if result.cancelled {
            "the build was cancelled before resolution"
        } else {
            "resolution was turned off (IndexOptions::resolve)"
        };
        return ResolutionOutcome::NotRun { reason: reason.into() };
    }
    let began = Instant::now();
    let total = result.references_stored;
    let batch = if options.resolve_batch > 0 {
        options.resolve_batch
    } else {
        DEFAULT_RESOLVE_BATCH
    };
    let mut report = |current| {
        progress(&IndexProgress {
            phase: IndexPhase::Resolving,
            current,
            total,
            current_file: None,
        })
    };
    report(0);
    let outcome = match (
        files,
        parallel_resolve_for(files.is_some(), options.parallel_resolve, options.resolve_workers, || {
            read_pool_machine(store.path())
        }),
    ) {
        (None, Some(parallel)) => match resolve_store_references_parallel(store, root, parallel, batch, &mut report) {
            Err(err) => ResolutionOutcome::Failed { error: err.to_string() },
            Ok(run) => {
                result.edges_created += run.edges;
                ResolutionOutcome::Ran(run)
            }
        },
        (files, _) => {
            let ctx = StoreContext::new(store, root);
            let imports = JsImportResolver::new();
            let run = match files {
                Some(files) => resolve_store_references_in_files_with_progress(
                    &resolve_store_parallel::store_writer(store),
                    &ctx,
                    Some(&imports),
                    files,
                    batch,
                    &mut report,
                ),
                None => resolve_store_references_with_progress(&resolve_store_parallel::store_writer(store), &ctx, Some(&imports), batch, &mut report),
            };
            match (run, ctx.errors.take()) {
                (Err(err), _) | (Ok(_), Some(err)) => ResolutionOutcome::Failed { error: err.to_string() },
                (Ok(run), None) => {
                    result.edges_created += run.edges;
                    ResolutionOutcome::Ran(run)
                }
            }
        }
    };
    result.timings.resolve_ms = elapsed_ms(began.elapsed());
    outcome
}
