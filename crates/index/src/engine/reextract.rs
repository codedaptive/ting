use std::time::{Duration, Instant};

use super::check_synthesis::check_synthesis;
use super::edit_scope::EditScope;
use super::layer_batch_size;
use super::prepare_replacement::prepare_replacement;
use super::replace_bundles::replace_bundles;
use super::sync_run::SyncRun;
use ::source_files::DiskFileSource;
use ::extract_base::ExtractCancel;
use ::store::layer_file::LayerFileReads;
use ::store::{BatchReport, EdgeKey};
use ::store::StoreError;
use crate::SyncResult;
use crate::index::{extract_one_with, frameworks_named, with_cancel_mirror};
use crate::count_bundle;
use crate::elapsed_ms;
use crate::flush_bundles;
use crate::pool_shape;
use crate::run_extraction_pool;
use crate::FileBundle;
use crate::FileOutcome;
use crate::IndexPhase;
use crate::IndexProgress;

pub(super) fn reextract(
    run: &SyncRun,
    paths: &[String],
    edits: &EditScope,
    result: &mut SyncResult,
    progress: &mut dyn FnMut(&IndexProgress),
    frameworks: &[String],
    pending: &mut bool,
) -> Result<Vec<String>, StoreError> {
    let (threads, window) = pool_shape(run.options);
    let per_batch = run.options.files_per_batch.max(1);
    let mut batch_size = run
        .options
        .time_left
        .map_or(per_batch, |left| layer_batch_size(None, left(), per_batch));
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
    let layer = if run.store.is_layered() {
        Some((run.store.held_paths()?, LayerFileReads::hides(run.store)?))
    } else {
        None
    };
    let mut nodes_removed = 0;
    let mut obsolete = Vec::new();
    let mut replace = |bundles: &[FileBundle], keys: &mut Vec<EdgeKey>| -> Result<BatchReport, StoreError> {
        let report = replace_bundles(run.store, bundles, keys, edits.layer)?;
        keys.clear();
        nodes_removed += report.deleted_nodes;
        Ok(report.written)
    };
    let token = ExtractCancel::new();
    let files = run.options.files.unwrap_or(&DiskFileSource);
    let extract = |i: usize| {
        let began = Instant::now();
        (
            extract_one_with(files, root, &paths[i], overrides, indexed_at, &frameworks_named(frameworks), &token),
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
        let layer = layer.as_ref().map(|(held, hides)| (held, hides));
        match prepare_replacement(run.store, &mut bundle, edits.rewritten, layer) {
            Ok((report, keys)) => {
                obsolete.extend(keys);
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
        if buffer.len() >= batch_size {
            let timing = run.options.time_left.map(|left| (left, buffer.len(), Instant::now()));
            if let Err(err) = flush_bundles(
                &mut buffer,
                &mut |bundles| replace(bundles, &mut obsolete),
                &mut result.extraction,
                &mut count,
                progress,
            ) {
                failure = Some(err);
                return false;
            }
            if let Some((left, files, start)) = timing {
                batch_size = layer_batch_size(Some((files, start.elapsed())), left(), per_batch);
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
        &mut |bundles| replace(bundles, &mut obsolete),
        &mut result.extraction,
        &mut count,
        progress,
    );
    result.nodes_removed += nodes_removed;
    flushed?;
    written.append(&mut waiting);
    Ok(written)
}
