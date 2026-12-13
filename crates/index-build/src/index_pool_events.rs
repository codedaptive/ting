//! `IndexPoolEvents`: what a cold build does with `run_watched_pool`'s events.

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use index_extract::count_bundle;
use index_types::elapsed_ms;
use index_extract::flush_bundles;
use index_extract::timed_out_bundle;
use index_extract::FileBundle;
use index_types::IndexResult;
use index_data::{IndexPhase, IndexProgress};
use index_workers::PoolEvents;
use ::shared::Language;
use ::store::{BatchReport, StoreError};

/// `index_repo`'s side of its extraction pool, one item per path of `paths`: the per-file budget, the `Parsing`
/// reports, a timed-out file's bundle, and the sink that counts each bundle and writes them `per_batch` at a time.
pub(super) struct IndexPoolEvents<'a> {
    pub(super) root: &'a Path,
    pub(super) paths: &'a [String],
    pub(super) overrides: &'a HashMap<String, Language>,
    /// A file's budget from `root` and its path (`IndexSeams::budget`).
    pub(super) budget: &'a dyn Fn(&Path, &str) -> Option<Duration>,
    pub(super) indexed_at: i64,
    pub(super) per_batch: usize,
    pub(super) result: &'a mut IndexResult,
    pub(super) buffer: Vec<FileBundle>,
    /// Files written so far.
    pub(super) written: usize,
    /// The store write that failed and stopped the pool.
    pub(super) failure: Option<StoreError>,
    pub(super) write: &'a mut dyn FnMut(&[FileBundle]) -> Result<BatchReport, StoreError>,
    pub(super) progress: &'a mut dyn FnMut(&IndexProgress),
    pub(super) cancelled: &'a dyn Fn() -> bool,
    /// Files handed over so far: each `Parsing` report's `current`.
    pub(super) handed: usize,
}

impl PoolEvents<(FileBundle, Duration)> for IndexPoolEvents<'_> {
    /// The `budget` function's answer for the file.
    fn budget(&mut self, i: usize) -> Option<Duration> {
        (self.budget)(self.root, &self.paths[i])
    }

    /// A pulse: the files handed over so far, with the file that just arrived out of order.
    fn arrived(&mut self, i: usize) {
        report_parsing(self.progress, self.handed, self.paths, i);
    }

    /// A pulse: the files handed over so far, with the file past its budget.
    fn late(&mut self, i: usize, _budget: Duration) {
        report_parsing(self.progress, self.handed, self.paths, i);
    }

    /// The file is recorded as `timed_out_bundle` makes it, its extraction time counted as `after`.
    fn abandoned(&mut self, i: usize, after: Duration) -> (FileBundle, Duration) {
        (timed_out_bundle(self.root, &self.paths[i], self.overrides, self.indexed_at, after), after)
    }

    /// Counts the bundle, reports it, and writes the buffer once it holds `per_batch` bundles; a write that fails
    /// is kept in `failure` and stops the pool, and so does cancellation.
    fn take(&mut self, i: usize, (bundle, took): (FileBundle, Duration)) -> bool {
        self.result.timings.extract_ms += elapsed_ms(took);
        count_bundle(self.result, &bundle);
        self.handed = i + 1;
        report_parsing(self.progress, self.handed, self.paths, i);
        self.buffer.push(bundle);
        if self.buffer.len() >= self.per_batch {
            if let Err(err) = flush_bundles(
                &mut self.buffer,
                &mut *self.write,
                self.result,
                &mut self.written,
                &mut *self.progress,
            ) {
                self.failure = Some(err);
                return false;
            }
        }
        !(self.cancelled)()
    }
}

/// A `Parsing` report on `paths[i]`, with `handed` files done.
fn report_parsing(progress: &mut dyn FnMut(&IndexProgress), handed: usize, paths: &[String], i: usize) {
    progress(&IndexProgress {
        phase: IndexPhase::Parsing,
        current: handed,
        total: paths.len(),
        current_file: Some(paths[i].clone()),
    });
}
