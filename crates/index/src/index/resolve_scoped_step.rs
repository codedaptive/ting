use std::ops::ControlFlow;
use std::path::Path;
use std::time::Instant;

use super::elapsed_ms::elapsed_ms;
use super::resolve_step::DEFAULT_RESOLVE_BATCH;
use super::{parallel_resolve_for, IndexOptions, IndexPhase, IndexProgress, IndexResult, ResolutionOutcome};
use crate::read_pool_machine;
use ::resolve::store_driver::resolve_store_references_in_files_with_progress;
use ::resolve::store_driver::resolve_store_references_parallel;
use ::resolve::store_driver::resolve_store_references_with_progress;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::StoreContext;
use ::store::Store;

pub(crate) fn resolve_scoped_step(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
    files: Option<&[String]>,
    stop: &dyn Fn() -> bool,
) -> ResolutionOutcome {
    const STOPPED: &str = "the build was stopped before resolution";
    let stopped = stop();
    if result.cancelled || stopped || !options.resolve {
        let reason = if result.cancelled {
            "the build was cancelled before resolution"
        } else if stopped {
            STOPPED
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
    let mut report = |current| -> ControlFlow<()> {
        progress(&IndexProgress {
            phase: IndexPhase::Resolving,
            current,
            total,
            current_file: None,
        });
        if stop() { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
    };
    if report(0).is_break() {
        return ResolutionOutcome::NotRun { reason: STOPPED.into() };
    }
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
                    store,
                    &ctx,
                    Some(&imports),
                    files,
                    batch,
                    &mut report,
                ),
                None => resolve_store_references_with_progress(store, &ctx, Some(&imports), batch, &mut report),
            };
            match (run, ctx.take_error()) {
                (Err(err), _) | (Ok(_), Some(err)) => ResolutionOutcome::Failed { error: err.to_string() },
                (Ok(run), None) => {
                    result.edges_created += run.edges;
                    ResolutionOutcome::Ran(run)
                }
            }
        }
    };
    if let ResolutionOutcome::Ran(run) = &outcome {
        result.cancelled |= run.stopped;
    }
    result.timings.resolve_ms = elapsed_ms(began.elapsed());
    outcome
}
