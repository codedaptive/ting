use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};

pub(crate) struct HeldMeasurementEnd {
    entered: mpsc::Receiver<()>,
    release: mpsc::Sender<()>,
    ended: Arc<AtomicBool>,
}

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

    pub(crate) fn assert_stop_waits(self, stop: impl FnOnce() + Send + 'static) {
        let (send, done) = mpsc::channel();
        let stopper = std::thread::spawn(move || {
            stop();
            send.send(self.ended.load(Ordering::SeqCst)).unwrap();
        });
        assert!(self.entered.recv().is_ok(), "stop never ended measurements");
        assert_eq!(done.try_recv(), Err(mpsc::TryRecvError::Empty));
        self.release.send(()).unwrap();
        assert_eq!(done.recv(), Ok(true));
        stopper.join().unwrap();
    }
}
