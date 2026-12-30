// codechi:test zit
use super::shut_down_within::shut_down_within;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

const HANG_GUARD: Duration = Duration::from_secs(10);

mod integration {
    use super::*;

    #[test]
    fn overrun_fires_for_a_blocked_stop_without_a_repeat() {
        let (overrun_tx, overrun_rx) = mpsc::channel();
        let overruns = Arc::new(AtomicUsize::new(0));
        let repeats = Arc::new(AtomicUsize::new(0));
        let overrun_calls = Arc::clone(&overruns);
        let repeat_calls = Arc::clone(&repeats);
        std::thread::spawn(move || {
            shut_down_within(
                Duration::from_millis(50),
                || loop { std::thread::park() },
                || false,
                move || {
                    overrun_calls.fetch_add(1, Ordering::SeqCst);
                    overrun_tx.send(()).unwrap();
                },
                move || {
                    repeat_calls.fetch_add(1, Ordering::SeqCst);
                },
            );
        });
        overrun_rx.recv_timeout(HANG_GUARD).expect("no overrun");
        assert_eq!(overruns.load(Ordering::SeqCst), 1);
        assert_eq!(repeats.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn repeat_fires_for_a_blocked_stop_without_an_overrun() {
        let (release_tx, release_rx) = mpsc::channel::<()>();
        let (done_tx, done_rx) = mpsc::channel();
        let overruns = Arc::new(AtomicUsize::new(0));
        let repeats = Arc::new(AtomicUsize::new(0));
        let overrun_calls = Arc::clone(&overruns);
        let repeat_calls = Arc::clone(&repeats);
        std::thread::spawn(move || {
            shut_down_within(
                Duration::from_secs(60),
                move || {
                    let _ = release_rx.recv();
                },
                || true,
                move || {
                    overrun_calls.fetch_add(1, Ordering::SeqCst);
                },
                move || {
                    repeat_calls.fetch_add(1, Ordering::SeqCst);
                    let _ = release_tx.send(());
                },
            );
            let _ = done_tx.send(());
        });
        done_rx
            .recv_timeout(HANG_GUARD)
            .expect("shutdown hung: the repeat did not release the stop");
        assert_eq!(repeats.load(Ordering::SeqCst), 1);
        assert_eq!(overruns.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn immediate_stop_joins_the_signal_thread_without_callbacks() {
        let (done_tx, done_rx) = mpsc::channel();
        let token = Arc::new(());
        let repeated_token = Arc::clone(&token);
        let overruns = Arc::new(AtomicUsize::new(0));
        let repeats = Arc::new(AtomicUsize::new(0));
        let overrun_calls = Arc::clone(&overruns);
        let repeat_calls = Arc::clone(&repeats);
        std::thread::spawn(move || {
            shut_down_within(
                Duration::from_secs(60),
                || {},
                move || {
                    let _ = &repeated_token;
                    false
                },
                move || {
                    overrun_calls.fetch_add(1, Ordering::SeqCst);
                },
                move || {
                    repeat_calls.fetch_add(1, Ordering::SeqCst);
                },
            );
            done_tx.send(()).unwrap();
        });
        done_rx.recv_timeout(HANG_GUARD).expect("shutdown hung");
        assert_eq!(overruns.load(Ordering::SeqCst), 0);
        assert_eq!(repeats.load(Ordering::SeqCst), 0);
        assert_eq!(Arc::strong_count(&token), 1);
    }
}
