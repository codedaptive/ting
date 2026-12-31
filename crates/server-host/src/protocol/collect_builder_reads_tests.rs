// codechi:test zut
use super::collect_builder_reads::collect_builder_reads;
use server_core::deadline::{Clock, Deadline};
use server_core::protocol::{LayerState, QueuePlace};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

struct FakeClock(Mutex<Instant>);

impl Clock for FakeClock {
    fn now(&self) -> Instant {
        *self.0.lock().unwrap()
    }
}

#[test]
fn collects_ready_reads_and_names_held_reads_in_order() {
    for (hold_layer, hold_queue, expected) in [
        (false, false, (Some(LayerState::Running), Some(QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 0 }), vec![])),
        (true, false, (None, Some(QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 0 }), vec!["layerBuild"])),
        (false, true, (Some(LayerState::Running), None, vec!["indexSync"])),
        (true, true, (None, None, vec!["layerBuild", "indexSync"])),
    ] {
        let clock = Arc::new(FakeClock(Mutex::new(Instant::now())));
        let deadline = Deadline::after(clock.clone(), Duration::from_millis(250));
        let (layer_tx, layer) = mpsc::channel();
        let (queue_tx, queue) = mpsc::channel();
        if !hold_layer {
            layer_tx.send(Some(LayerState::Running)).unwrap();
        }
        if !hold_queue {
            queue_tx.send(Some(QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 0 })).unwrap();
        }
        *clock.0.lock().unwrap() += Duration::from_millis(300);
        assert_eq!(collect_builder_reads(&deadline, layer, queue), expected, "hold_layer={hold_layer} hold_queue={hold_queue}");
    }
}
