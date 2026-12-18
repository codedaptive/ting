use std::path::Path;
use std::sync::mpsc::SyncSender;

use super::count_change_core::{count_change_core, CountPhase};
use super::left_out_paths::left_out_paths;
use super::measurement_pending::Answer;
use super::measurement_stop::MeasurementStop;
use ::source_files::ScanConfig;
use ::store::Store;
use ::store::StoreError;

#[cfg(test)]
pub(super) type MeasurementHook = Option<super::measurement_phase::PhaseHook>;
#[cfg(not(test))]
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
        #[cfg(test)]
        if let Some(hook) = &_hook {
            hook(super::measurement_phase::MeasurementPhase::Reader, stop);
        }
        if stop.requested() {
            return Err(CountError::Stopped);
        }
        let reader = Store::open_reader(database)?;
        let left_out = left_out_paths(&::shared::git::default_vcs(), root);
        count_change_core(root, &reader, scan, &left_out, |phase| {
            #[cfg(test)]
            if matches!(phase, CountPhase::Classified(..)) {
                super::measurement_phase::observe(phase, stop, &_hook);
                return Ok(());
            }
            checkpoint(progress, stop)?;
            #[cfg(test)]
            super::measurement_phase::observe(phase, stop, &_hook);
            #[cfg(not(test))]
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
