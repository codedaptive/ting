//! Open the pinned index reader and run the shared count core with cooperative checkpoints.

use std::path::Path;
use std::sync::mpsc::SyncSender;

use super::count_change_core::count_change_core;
use super::measurement_pending::Answer;
use super::measurement_stop::MeasurementStop;
use ::source_files::ScanConfig;
use ::store::Store;
use ::store::StoreError;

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
) -> Answer {
    let count = || -> Result<_, CountError> {
        checkpoint(progress, stop)?;
        let reader = Store::open_reader(database)?;
        count_change_core(root, &reader, scan, || checkpoint(progress, stop))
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
