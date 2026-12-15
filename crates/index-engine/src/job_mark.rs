//! `JobMark`: a sync's incomplete mark, set once, whether it is set, and whether the sync finishes a job cut short.

use graph_data::IndexCompletion;
use store_handle::Store;
use store_kit::StoreError;

/// The incomplete mark of a sync that owns its job (server spec rule 56), and whether this sync set it: an owned
/// sync finishes its job exactly when it is set (`finish_sync`). The sync's entry point opens it (`sync_repo` before
/// healing the segment vocabulary and zero-node rows, `sync_paths` after routing, before its vocabulary heal) and
/// hands it to `run_sync`. It is set (`Store::begin_index_job`, stamped `at`) at most once, by the first of:
/// - `open`, when the index's own completion (`Store::own_completion`) is not `IndexCompletion::Complete` (cut short,
///   or never finished): the sync finishes that work, so it owns the mark even when it writes no row, and `resumes`
///   says so;
/// - `mark`, called with whether a row write is about to follow, the first time it is called with `true`.
///
/// Setting the mark writes nothing else: the recorded commit and dirty set stay as the last finished job left them
/// until the sync's finishing write replaces them (`finish_sync`), so a sync cut short leaves the mark and the last
/// finished revision.
///
/// The mark and the completion belong to the index the sync writes (server spec rule 52, "on that index"): on an
/// overlay write handle (`LayeredStore::into_store`) that is the top layer's own completion, never the stack's, so a
/// complete layer over an incomplete or unrecorded base is complete here; the stack's completion only labels answers
/// (rule 56).
///
/// A sync that writes no row on a complete index sets none and finishes nothing. With `job_step` (the sync is one
/// step of its caller's job, `IndexOptions::job_step`) the caller's job owns the mark: `open` reads nothing and sets
/// nothing, and the first `mark(true)` calls the caller's `step_begin` hook (`IndexOptions::step_begin`) in place of
/// `begin_index_job`, so the caller begins its job right before the step's first row write; with no hook it is never
/// set. A write error, or the hook's, is returned; a failed begin is tried again by a later `mark`.
pub(super) struct JobMark<'a> {
    store: &'a Store,
    at: i64,
    job_step: bool,
    step_begin: Option<&'a dyn Fn() -> Result<(), StoreError>>,
    set: bool,
    resumes: bool,
}

impl<'a> JobMark<'a> {
    /// The mark of a sync starting now; reads the index's own completion unless `job_step`, and returns its error.
    /// `step_begin` is the caller's hook for a job step; a sync that owns its job ignores it.
    pub(super) fn open(
        store: &'a Store,
        at: i64,
        job_step: bool,
        step_begin: Option<&'a dyn Fn() -> Result<(), StoreError>>,
    ) -> Result<Self, StoreError> {
        let resumes = !job_step && store.own_completion()? != IndexCompletion::Complete;
        let mut mark = JobMark { store, at, job_step, step_begin, set: false, resumes };
        mark.mark(resumes)?;
        // Vocabulary repair is advisory. A failure to begin the job must stop the sync.
        let mut mark_failed = false;
        let healed = store.heal_segment_vocab_if_empty_before(|| mark.mark(true).inspect_err(|_| mark_failed = true));
        if mark_failed {
            healed?;
        }
        Ok(mark)
    }

    /// Sets the mark when `writes` and it is not set yet: `begin_index_job` for an owned sync, the `step_begin` hook
    /// for a job step, nothing for a job step without one.
    pub(super) fn mark(&mut self, writes: bool) -> Result<(), StoreError> {
        if self.set || !writes {
            return Ok(());
        }
        match (self.job_step, self.step_begin) {
            (false, _) => self.store.begin_index_job(self.at)?,
            (true, Some(begin)) => begin()?,
            (true, None) => return Ok(()),
        }
        self.set = true;
        Ok(())
    }

    /// Whether this sync set the mark.
    pub(super) fn is_set(&self) -> bool {
        self.set
    }

    /// Whether `open` found the index's own completion (the top layer's on an overlay handle) not complete: the sync
    /// finishes a job cut short (or never finished), so the commit and dirty set it records are not a finished
    /// state's, and `run_sync` rebuilds the search sidecar from the store in place of sending the sync's batch when the sync succeeds.
    pub(super) fn resumes(&self) -> bool {
        self.resumes
    }
}
