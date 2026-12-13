use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc};
use std::time::Duration;
use notify::{Event, EventKind};
use notify::event::ModifyKind;
use watcher_worker::{run_worker, WorkerMessage};
use watcher_events::{WatchState, SharedStatus};
use watcher_policy::WatchOptions;
use shared::test_support::TempDir;

#[test]
fn emits_a_burst_when_its_deadline_passes_and_ends_on_stop() {
    let root = &TempDir::new("worker").path;
    std::fs::write(root.join("a.rs"), "").unwrap();
    let (sets, emitted) = mpsc::channel();
    let shared = Arc::new(SharedStatus::default());
    let options = WatchOptions { debounce: Duration::from_millis(100), ..WatchOptions::default() };
    let state = WatchState::new(root, &options, Box::new(move |set| sets.send(set).unwrap()), shared.clone(), false, 100);
    shared.running.store(true, Ordering::SeqCst);
    let (send, inbox) = mpsc::channel();
    let worker = std::thread::spawn(move || run_worker(state, inbox));
    send.send(WorkerMessage::Event(Ok(Event::new(EventKind::Modify(ModifyKind::Any)).add_path(root.join("a.rs"))))).unwrap();
    let set = emitted.recv_timeout(Duration::from_secs(5)).expect("the burst after the 100 ms quick window");
    assert_eq!(set.changed, ["a.rs"]);
    send.send(WorkerMessage::Stop).unwrap();
    worker.join().unwrap();
    assert!(!shared.running.load(Ordering::SeqCst));
}

#[test]
fn ends_when_every_sender_is_gone() {
    let root = &TempDir::new("worker-hangup").path;
    let shared = Arc::new(SharedStatus::default());
    let state = WatchState::new(root, &WatchOptions::default(), Box::new(|_| {}), shared.clone(), false, 100);
    shared.running.store(true, Ordering::SeqCst);
    let (send, inbox) = mpsc::channel::<WorkerMessage>();
    let worker = std::thread::spawn(move || run_worker(state, inbox));
    drop(send);
    worker.join().unwrap();
    assert!(!shared.running.load(Ordering::SeqCst));
}
