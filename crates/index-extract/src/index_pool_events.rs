//! `IndexPoolEvents`: what a cold build does with `run_watched_pool`'s events.

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use crate::count_bundle;
use index_time::elapsed_ms;
use crate::flush_bundles;
use crate::timed_out_bundle;
use crate::FileBundle;
use index_data::IndexResult;
use index_data::{IndexPhase, IndexProgress};
use index_pool_api::PoolEvents;
use shared_model::Language;
use graph_data::{BatchReport, GraphError};

/// `index_repo`'s side of its extraction pool, one item per path of `paths`: the per-file budget, the `Parsing`
/// reports, a timed-out file's bundle, and the sink that counts each bundle and writes them `per_batch` at a time.
pub struct IndexPoolEvents<'a, R> {
    /// File contents used when a worker times out.
    pub sources: &'a dyn source_api::SourceAccess,
    pub root: &'a Path,
    pub paths: &'a [String],
    pub overrides: &'a HashMap<String, Language>,
    /// A file's budget from `root` and its path (`IndexSeams::budget`).
    pub budget: &'a dyn Fn(&Path, &str) -> Option<Duration>,
    pub indexed_at: i64,
    pub per_batch: usize,
    pub result: &'a mut IndexResult<R>,
    pub buffer: Vec<FileBundle>,
    /// Files written so far.
    pub written: usize,
    /// The store write that failed and stopped the pool.
    pub failure: Option<GraphError>,
    pub write: &'a mut dyn FnMut(&[FileBundle]) -> Result<BatchReport, GraphError>,
    pub progress: &'a mut dyn FnMut(&IndexProgress),
    pub cancelled: &'a dyn Fn() -> bool,
    /// Files handed over so far: each `Parsing` report's `current`.
    pub handed: usize,
}

impl<R> PoolEvents<(FileBundle, Duration)> for IndexPoolEvents<'_, R> {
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
        (timed_out_bundle(self.sources, self.root, &self.paths[i], self.overrides, self.indexed_at, after), after)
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
