// codechi:test rit
use std::sync::Arc;

use super::measurement_phase::PhaseHook;
use super::measurement_stop::MeasurementStop;
use ::source_files::ScanConfig;

#[test]
fn a_stop_requested_before_work_opens_no_reader_and_emits_no_phase() {
    let stop = MeasurementStop::default();
    stop.request();
    let (progress, receive) = std::sync::mpsc::sync_channel(0);
    let hook: PhaseHook = Arc::new(|_, _| panic!("stopped work must not enter a native phase"));
    let answer = super::measurement_worker::measurement_worker(
        std::path::Path::new("unused-root"),
        std::path::Path::new("missing-index.db"),
        &ScanConfig::default(),
        &progress,
        &stop,
        Some(hook),
    );
    assert_eq!(answer.unwrap(), None, "the missing index is never opened");
    assert!(matches!(receive.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty)));
}
