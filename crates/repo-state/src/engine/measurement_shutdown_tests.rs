// codechi:test zit
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::bounded_measurement::bounded_measurement;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_test_support::LIMIT;

#[test]
fn all_live_workers_receive_stop_before_shutdown_joins_any() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let mut callers = Vec::new();
    let mut releases = Vec::new();
    let mut stops = Vec::new();
    for root in ["stop-first", "stop-second"] {
        let (release, held) = mpsc::channel::<()>();
        let (ready, entered) = mpsc::channel();
        let (stopped, stop_seen) = mpsc::channel();
        releases.push(release);
        stops.push(stop_seen);
        callers.push(std::thread::spawn(move || {
            bounded_measurement(
                &REGISTRY,
                Path::new(root),
                Path::new("pinned.db"),
                Duration::from_secs(60),
                &Instant::now,
                move |_, stop| {
                    ready.send(()).unwrap();
                    while !stop.requested() {
                        std::thread::yield_now();
                    }
                    stopped.send(()).unwrap();
                    let _ = held.recv();
                    Ok(None)
                },
            )
        }));
        entered.recv_timeout(LIMIT).expect("the worker entered");
    }
    let (done, ended) = mpsc::channel();
    let shutdown = std::thread::spawn(move || {
        REGISTRY.end();
        done.send(()).unwrap();
    });
    let both_stopped = stops
        .into_iter()
        .all(|stop| stop.recv_timeout(LIMIT).is_ok());
    let slots = REGISTRY.unfinished();
    let premature = ended.try_recv().is_ok();
    let answers = callers
        .into_iter()
        .map(|caller| caller.join().unwrap())
        .collect::<Vec<_>>();
    drop(releases);
    shutdown.join().unwrap();
    assert!(
        both_stopped,
        "shutdown cannot join the first worker before stopping the second"
    );
    assert!(!premature, "flags and settled callers are not thread exit");
    assert_eq!(
        slots, 2,
        "both live slots remain occupied throughout shutdown"
    );
    assert!(
        answers.into_iter().all(|answer| matches!(answer, Ok(None))),
        "active owners settle while work is still blocked"
    );
    assert!(REGISTRY.is_idle(), "shutdown joins both true exits");
}
