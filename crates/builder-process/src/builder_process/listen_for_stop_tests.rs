// codechi:test zit
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

use super::listen_for_stop::listen_for_stop;
use super::process_event::ProcessEvent;

mod integration {
    use super::*;

    #[test]
    fn an_injected_source_is_watched_without_process_handlers() {
        let signal = Arc::new(AtomicBool::new(false));
        let source = signal.clone();
        let (events, heard) = mpsc::channel();
        let listening = listen_for_stop(Some(Arc::new(move || source.load(Ordering::SeqCst))), events).unwrap();
        assert!(listening.1.is_none(), "an injected source installs no handlers");
        signal.store(true, Ordering::SeqCst);
        assert_eq!(heard.recv_timeout(Duration::from_secs(5)).unwrap(), ProcessEvent::Signalled);
        drop(listening);
        assert_eq!(heard.try_recv(), Err(mpsc::TryRecvError::Disconnected));
    }
}
