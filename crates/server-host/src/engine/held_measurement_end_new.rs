use super::held_measurement_end::HeldMeasurementEnd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};

impl HeldMeasurementEnd {
    pub(crate) fn new() -> (Arc<dyn Fn() + Send + Sync>, Self) {
        let (enter, entered) = mpsc::channel();
        let (release, released) = mpsc::channel();
        let released = Mutex::new(released);
        let held = Self {
            entered,
            release,
            ended: Arc::new(AtomicBool::new(false)),
        };
        let ended = held.ended.clone();
        let end = move || {
            enter.send(()).unwrap();
            if released.lock().unwrap().recv().is_ok() {
                ended.store(true, Ordering::SeqCst);
            }
        };
        (Arc::new(end), held)
    }
}
