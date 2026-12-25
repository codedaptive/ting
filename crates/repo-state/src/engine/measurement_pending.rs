use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::Receiver;
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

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
    pub(super) waiters: AtomicUsize,
    pub(super) waiting: AtomicUsize,
    pub(super) receive: Mutex<Option<Receiver<Answer>>>,
    database: PathBuf,
    settled: Mutex<Option<Settled>>,
    changed: Condvar,
}

impl MeasurementPending {
    pub(super) fn new(database: PathBuf) -> Self {
        Self {
            stop: MeasurementStop::default(),
            #[cfg(test)]
            waiters: AtomicUsize::new(1),
            waiting: AtomicUsize::new(1),
            receive: Mutex::new(None),
            database,
            settled: Mutex::new(None),
            changed: Condvar::new(),
        }
    }

    pub(super) fn database(&self) -> &Path {
        &self.database
    }

    pub(super) fn settle(&self, answer: Answer) {
        {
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
        drop(
            self.receive
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take(),
        );
    }

    pub(super) fn settled_answer(&self) -> Option<Answer> {
        let mut settled = self.settled.lock().unwrap_or_else(PoisonError::into_inner);
        settled.as_mut().map(|answer| self.share(answer))
    }

    pub(super) fn wait_slice(&self, slice: Duration) {
        let settled = self.settled.lock().unwrap_or_else(PoisonError::into_inner);
        if settled.is_none() {
            drop(
                self.changed
                    .wait_timeout(settled, slice)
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
