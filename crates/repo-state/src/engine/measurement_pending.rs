//! One pending answer, shared by overlapping callers without requiring StoreError to be Clone.

use std::path::PathBuf;
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::measurement_budget_left::measurement_budget_left;
use super::measurement_stop::MeasurementStop;
use super::PendingChangeCounts;
use ::store::StoreError;

pub(super) type Answer = Result<Option<PendingChangeCounts>, StoreError>;

struct Settled {
    original: Option<StoreError>,
    repeated: Result<Option<PendingChangeCounts>, String>,
}

pub(super) struct MeasurementPending {
    pub(super) stop: MeasurementStop,
    #[cfg(test)]
    pub(super) waiters: std::sync::atomic::AtomicUsize,
    database: PathBuf,
    settled: Mutex<Option<Settled>>,
    changed: Condvar,
}

impl MeasurementPending {
    pub(super) fn new(database: PathBuf) -> Self {
        Self {
            stop: MeasurementStop::default(),
            #[cfg(test)]
            waiters: std::sync::atomic::AtomicUsize::new(1),
            database,
            settled: Mutex::new(None),
            changed: Condvar::new(),
        }
    }

    pub(super) fn settle(&self, answer: Answer) {
        let mut settled = self.settled.lock().unwrap_or_else(PoisonError::into_inner);
        if settled.is_some() {
            return;
        }
        *settled = Some(match answer {
            Ok(counts) => Settled {
                original: None,
                repeated: Ok(counts),
            },
            Err(error) => Settled {
                repeated: Err(error.to_string()),
                original: Some(error),
            },
        });
        self.stop.request();
        self.changed.notify_all();
    }

    pub(super) fn answer(&self) -> Answer {
        let mut settled = self.settled.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if let Some(answer) = settled.as_mut() {
                return self.share(answer);
            }
            settled = self
                .changed
                .wait(settled)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    pub(super) fn answer_by(
        &self,
        timeout: Duration,
        start: Instant,
        wall: Instant,
        clock: &(dyn Fn() -> Instant + Sync),
    ) -> Answer {
        let mut first_look = true;
        loop {
            let left = measurement_budget_left(timeout, start, wall, clock);
            let mut settled = self.settled.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(answer) = settled.as_mut() {
                return if first_look || left.is_some() {
                    self.share(answer)
                } else {
                    Ok(None)
                };
            }
            first_look = false;
            let Some(left) = left else {
                return Ok(None);
            };
            drop(
                self.changed
                    .wait_timeout(settled, left.min(Duration::from_millis(10)))
                    .unwrap_or_else(PoisonError::into_inner),
            );
        }
    }

    fn share(&self, answer: &mut Settled) -> Answer {
        if let Some(error) = answer.original.take() {
            return Err(error);
        }
        answer
            .repeated
            .clone()
            .map_err(|reason| StoreError::Unreadable {
                path: self.database.clone(),
                reason,
            })
    }
}
