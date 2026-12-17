//! Open the pinned index reader and run the shared count core with cooperative checkpoints.

use std::path::Path;
use std::sync::mpsc::SyncSender;

use super::count_change_core::{count_change_core, CountPhase};
use super::measurement_pending::Answer;
use super::measurement_stop::MeasurementStop;
use ::shared_model::ScanConfig;
use ::store_handle::Store;
use ::store_kit::StoreError;

#[cfg(any(debug_assertions, feature = "test-support"))]
pub(super) type MeasurementHook = Option<super::measurement_phase::PhaseHook>;
#[cfg(not(any(debug_assertions, feature = "test-support")))]
pub(super) type MeasurementHook = ();

enum CountError {
    Stopped,
    Store(StoreError),
}

impl From<StoreError> for CountError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

pub(super) fn measurement_worker(
    root: &Path,
    database: &Path,
    scan: &ScanConfig,
    progress: &SyncSender<Answer>,
    stop: &MeasurementStop,
    _hook: MeasurementHook,
) -> Answer {
    let count = || -> Result<_, CountError> {
        checkpoint(progress, stop)?;
        #[cfg(any(debug_assertions, feature = "test-support"))]
        if let Some(hook) = &_hook {
            hook(super::measurement_phase::MeasurementPhase::Reader, stop);
        }
        if stop.requested() {
            return Err(CountError::Stopped);
        }
        let reader = Store::open_reader(database)?;
        count_change_core(&source_files::DiskSource, root, &reader, scan, |phase| {
            #[cfg(any(debug_assertions, feature = "test-support"))]
            if matches!(phase, CountPhase::Classified(..)) {
                // Observe completion without adding a test-only cancellation or progress boundary.
                super::measurement_phase::observe(phase, stop, &_hook);
                return Ok(());
            }
            checkpoint(progress, stop)?;
            #[cfg(any(debug_assertions, feature = "test-support"))]
            super::measurement_phase::observe(phase, stop, &_hook);
            #[cfg(not(any(debug_assertions, feature = "test-support")))]
            if let CountPhase::Candidate(path) = phase {
                let _ = path;
            }
            if stop.requested() {
                Err(CountError::Stopped)
            } else {
                Ok(())
            }
        })
    };
    match count() {
        Ok(counts) => Ok(Some(counts)),
        Err(CountError::Stopped) => Ok(None),
        Err(CountError::Store(error)) => Err(error),
    }
}

fn checkpoint(progress: &SyncSender<Answer>, stop: &MeasurementStop) -> Result<(), CountError> {
    if stop.requested() || progress.send(Ok(None)).is_err() || stop.requested() {
        return Err(CountError::Stopped);
    }
    Ok(())
}
