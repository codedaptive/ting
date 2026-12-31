// codechi:test zit
use super::count_change_core::CountPhase;
use super::measurement_phase::{observe, MeasurementPhase, PhaseHook};
use super::measurement_stop::MeasurementStop;
use super::PendingChangeCounts;
use std::sync::{Arc, Mutex};

#[test]
fn discovered_is_a_stop_checkpoint_without_an_extra_native_phase() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    let hook: PhaseHook = Arc::new(move |phase, _| {
        log.lock().unwrap().push(phase);
    });
    let stop = MeasurementStop::default();
    observe(CountPhase::Discovered, &stop, &Some(hook.clone()));
    observe(CountPhase::Candidate("a.rs"), &stop, &Some(hook));
    assert_eq!(
        *seen.lock().unwrap(),
        vec![MeasurementPhase::Candidate("a.rs".into())]
    );
}

#[test]
fn classified_reports_the_completed_path_and_applied_counts() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    let hook: PhaseHook = Arc::new(move |phase, _| {
        log.lock().unwrap().push(phase);
    });
    let counts = PendingChangeCounts {
        modified: 1,
        ..Default::default()
    };
    observe(
        CountPhase::Classified("a.rs", counts),
        &MeasurementStop::default(),
        &Some(hook),
    );
    assert_eq!(
        *seen.lock().unwrap(),
        vec![MeasurementPhase::Classified("a.rs".into(), counts)]
    );
}
