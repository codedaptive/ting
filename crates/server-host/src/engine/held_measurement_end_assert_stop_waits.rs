use super::held_measurement_end::HeldMeasurementEnd;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::Duration;

const GUARD: Duration = Duration::from_secs(5);

impl HeldMeasurementEnd {
    pub(crate) fn assert_stop_waits(self, stop: impl FnOnce() + Send + 'static) {
        let (send, done) = mpsc::channel();
        let ended = self.ended.clone();
        let stopper = std::thread::spawn(move || {
            stop();
            send.send(ended.load(Ordering::SeqCst)).unwrap();
        });
        assert!(self.entered.recv_timeout(GUARD).is_ok(), "stop never ended measurements");
        assert_eq!(done.try_recv(), Err(mpsc::TryRecvError::Empty));
        self.release.send(()).unwrap();
        assert_eq!(done.recv_timeout(GUARD), Ok(true));
        stopper.join().unwrap();
    }
}
