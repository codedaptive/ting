// codechi:test zit
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

use super::process_event::ProcessEvent;
use super::watch_stop_signal::watch_stop_signal;

mod integration {
    use super::*;

    #[test]
    fn an_injected_source_sends_one_signal_event() {
        let signal = Arc::new(AtomicBool::new(false));
        let source = signal.clone();
        let (events, heard) = mpsc::channel();
        let watch = watch_stop_signal(Arc::new(move || source.load(Ordering::SeqCst)), events).unwrap();
        assert!(heard.try_recv().is_err());
        signal.store(true, Ordering::SeqCst);
        assert_eq!(heard.recv_timeout(Duration::from_secs(5)).unwrap(), ProcessEvent::Signalled);
        drop(watch);
        assert_eq!(heard.try_recv(), Err(mpsc::TryRecvError::Disconnected));
    }

    #[test]
    fn dropping_the_watch_joins_it_and_releases_its_source() {
        let source = Arc::new(|| false);
        let (events, heard) = mpsc::channel();
        let watch = watch_stop_signal(source.clone(), events).unwrap();
        drop(watch);
        assert_eq!(Arc::strong_count(&source), 1);
        assert_eq!(heard.try_recv(), Err(mpsc::TryRecvError::Disconnected));
    }
}
