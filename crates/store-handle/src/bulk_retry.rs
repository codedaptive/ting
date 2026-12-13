//! `Store::with_bulk_index_window_retrying`: the body of `Store::with_bulk_index_window`, which retries a brief
//! SQLITE_BUSY on the window's drop or recreate on a writer with no busy handler, with the wait passed in.

use crate::bracket_error;
use crate::window_busy_pause;
use crate::Store;
use persistence_kit::Storage;
use std::time::Duration;
use store_kit::StoreError;
use store_schema::BULK_WINDOW_INDEXES;

/// The Kit sets no busy handler for a busy timeout under a millisecond, so a writer below it fails a busy DDL step
/// at once; one at or above a millisecond waits in SQLite and gets no retry here.
const NO_BUSY_HANDLER_BELOW_SECS: f64 = 0.001;

impl Store {
    /// The body of `Store::with_bulk_index_window`. On a writer with no busy handler (busy timeout under a
    /// millisecond), a Kit SQLITE_BUSY is retried, and no other error: a BUSY drop reruns the whole window (`f` not
    /// yet run); a BUSY recreate after `f` succeeded reruns only an empty window, which re-drops what exists and
    /// recreates every index. One failure count spans the call; `window_busy_pause` gives each wait and the bound,
    /// past which the latest BUSY returns as `StoreError::Kit`. `f` runs at most once, and its own error returns
    /// unretried. `pause` is the wait: `Store::with_bulk_index_window` passes `std::thread::sleep`; tests pass a
    /// closure that releases the lock holder.
    pub(crate) fn with_bulk_index_window_retrying<T>(
        &self,
        f: impl FnOnce(&Store) -> Result<T, StoreError>,
        pause: &mut dyn FnMut(Duration),
    ) -> Result<T, StoreError> {
        self.db().require_writer()?;
        let mut f = Some(f);
        let mut failures = 0;
        loop {
            let mut outcome = None;
            let window = self.db().storage().with_indices_dropped(&BULK_WINDOW_INDEXES, &mut || {
                let Some(f) = f.take() else {
                    return Err(bracket_error("with_bulk_index_window", "the block already ran"));
                };
                if outcome.insert(f(self)).is_err() {
                    return Err(bracket_error("with_bulk_index_window", "the block failed"));
                }
                Ok(())
            });
            match (window, outcome) {
                (_, Some(Err(err))) => return Err(err),
                (Ok(()), Some(Ok(value))) => return Ok(value),
                (Err(err), Some(Ok(value))) => {
                    return self.recreate_retrying(StoreError::Kit(err), value, &mut failures, pause)
                }
                (Err(err), None) => self.wait_or_give_up(StoreError::Kit(err), &mut failures, pause)?,
                (Ok(()), None) => {
                    return Err(StoreError::Kit(bracket_error(
                        "with_bulk_index_window",
                        "the window did not run the block",
                    )))
                }
            }
        }
    }

    /// After `f` succeeded and the recreate failed with `err`: wait and rerun an empty window until it closes
    /// cleanly (then `value`), the error is not a retryable BUSY, or the bound is reached.
    fn recreate_retrying<T>(
        &self,
        mut err: StoreError,
        value: T,
        failures: &mut u32,
        pause: &mut dyn FnMut(Duration),
    ) -> Result<T, StoreError> {
        loop {
            self.wait_or_give_up(err, failures, pause)?;
            match self.db().storage().with_indices_dropped(&BULK_WINDOW_INDEXES, &mut || Ok(())) {
                Ok(()) => return Ok(value),
                Err(next) => err = StoreError::Kit(next),
            }
        }
    }

    /// Count `err` as a failure and wait its pause, or return it: when it is not a retryable BUSY, or the count is
    /// past `window_busy_pause`'s bound.
    fn wait_or_give_up(
        &self,
        err: StoreError,
        failures: &mut u32,
        pause: &mut dyn FnMut(Duration),
    ) -> Result<(), StoreError> {
        if self.db().busy_timeout_secs >= NO_BUSY_HANDLER_BELOW_SECS || !err.is_busy() {
            return Err(err);
        }
        *failures += 1;
        match window_busy_pause(*failures) {
            Some(duration) => {
                pause(duration);
                Ok(())
            }
            None => Err(err),
        }
    }
}
