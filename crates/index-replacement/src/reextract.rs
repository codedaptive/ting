//! `reextract`: extract a sync's added and modified files again and replace their rows.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use index_sync::check_synthesis;
use crate::prepare_replacement::prepare_replacement;
use crate::replace_bundles::replace_bundles;
use index_sync::SyncRun;
use ::extract_base::ExtractCancel;
use ::store::BatchReport;
use ::store::StoreError;
use index_sync::SyncResult;
use index_extract::extract_one_with;
use index_frameworks::frameworks_named;
use index_types::with_cancel_mirror;
use index_extract::count_bundle;
use index_types::elapsed_ms;
use index_extract::flush_bundles;
use index_types::pool_shape;
use index_workers::run_extraction_pool;
use index_extract::FileBundle;
use index_extract::FileOutcome;
use index_types::IndexPhase;
use index_types::IndexProgress;

/// The fork's "index changed files" loop, on the cold build's pieces: `paths` are extracted with `extract_one_with` on
/// `run_extraction_pool`'s threads with the detected `frameworks` rebuilt per file, then handed over in order
/// (fork `4fdda779`, `src/extraction/index.ts`:2618-2622). For each, `prepare_replacement` adds the edges and
/// references other files' edges into it become (sources in `rewritten`, the files this sync removes or extracts
/// again, left out), after `check_synthesis` has marked synthesis pending (into `pending`) when the file, by its
/// stored rows or its new text, makes synthesis due; the bundles are written `files_per_batch` per transaction,
/// each transaction deleting the batch's old rows and writing its new ones (`replace_bundles` through
/// `flush_bundles`), counted into `result.extraction` and `result.nodes_removed`. A file whose extraction or read
/// failed is added to `result.failed`. Cancellation stops after the file being handed over, as in `index_repo`, and
/// the files being extracted stop at their next check point (`with_cancel_mirror`); one handed over after that is recorded `Failed` with
/// `kernel_cancelled`. A store error from the check or the writes ends the run with that error.
///
/// Returns the paths whose new rows were written, in order: what the search sidecar is told to replace.
pub fn reextract(
    run: &SyncRun,
    paths: &[String],
    rewritten: &HashSet<String>,
    result: &mut SyncResult,
    progress: &mut dyn FnMut(&IndexProgress),
    frameworks: &[String],
    pending: &mut bool,
) -> Result<Vec<String>, StoreError> {
    let (threads, window) = pool_shape(run.options);
    let per_batch = run.options.files_per_batch.max(1);
    // The pool's threads get only what extraction reads: `run` holds the options' git, which is not shared across
    // threads.
    let scan = run.options.scan.clone().unwrap_or_default();
    let (root, overrides, indexed_at) = (run.root, &scan.overrides, run.indexed_at);
    let total = paths.len();
    let (mut buffer, mut waiting, mut written, mut count, mut failure) = (
        Vec::with_capacity(per_batch),
        Vec::new(),
        Vec::new(),
        0,
        None,
    );
    let mut nodes_removed = 0;
    let mut replace = |bundles: &[FileBundle]| -> Result<BatchReport, StoreError> {
        let report = replace_bundles(run.store, bundles)?;
        nodes_removed += report.deleted_nodes;
        Ok(report.written)
    };
    let token = ExtractCancel::new();
    let extract = |i: usize| {
        let began = Instant::now();
        (
            extract_one_with(root, &paths[i], overrides, indexed_at, &frameworks_named(frameworks), &token),
            began.elapsed(),
        )
    };
    let sink = |i: usize, (mut bundle, took): (FileBundle, Duration)| {
        let extraction = &mut result.extraction;
        extraction.timings.extract_ms += elapsed_ms(took);
        count_bundle(extraction, &bundle);
        if matches!(
            bundle.outcome,
            FileOutcome::Deferred | FileOutcome::Failed | FileOutcome::ReadError
        ) {
            result.failed.push(bundle.path.clone());
        }
        let current_file = Some(bundle.path.clone());
        progress(&IndexProgress {
            phase: IndexPhase::Parsing,
            current: i + 1,
            total,
            current_file,
        });
        let began = Instant::now();
        if let Err(err) = check_synthesis(run, pending, &bundle.path, bundle.text.as_deref()) {
            failure = Some(err);
            return false;
        }
        match prepare_replacement(run.store, &mut bundle, rewritten) {
            Ok(report) => {
                result.edges_reattached += report.edges_reattached;
                result.references_resurrected += report.references_resurrected;
            }
            Err(err) => {
                failure = Some(err);
                return false;
            }
        }
        result.extraction.timings.write_ms += elapsed_ms(began.elapsed());
        waiting.push(bundle.path.clone());
        buffer.push(bundle);
        if buffer.len() >= per_batch {
            if let Err(err) = flush_bundles(
                &mut buffer,
                &mut replace,
                &mut result.extraction,
                &mut count,
                progress,
            ) {
                failure = Some(err);
                return false;
            }
            written.append(&mut waiting);
        }
        !run.cancelled()
    };
    with_cancel_mirror(run.cancel, &token, || run_extraction_pool(total, threads, window, extract, sink));
    if let Some(err) = failure {
        return Err(err);
    }
    let flushed = flush_bundles(
        &mut buffer,
        &mut replace,
        &mut result.extraction,
        &mut count,
        progress,
    );
    result.nodes_removed += nodes_removed;
    flushed?;
    written.append(&mut waiting);
    Ok(written)
}
