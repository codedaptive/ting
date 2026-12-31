// codechi:test rit
use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc};
use std::time::Duration;

use notify::event::ModifyKind;
use notify::EventKind;

use super::run_worker::run_worker;
use super::shared_status::SharedStatus;
use super::watch_state::WatchState;
use super::watcher_test_support::{event, state_for};
use super::worker_message::WorkerMessage;
use super::WatchOptions;
use ::repo_state::git::temp_dir;

#[test]
fn emits_a_burst_when_its_deadline_passes_and_ends_on_stop() {
    let root = temp_dir("worker");
    std::fs::write(root.join("a.rs"), "").unwrap();
    let (sets, emitted) = mpsc::channel();
    let shared = Arc::new(SharedStatus::default());
    let options = WatchOptions { debounce: Duration::from_millis(100), ..WatchOptions::default() };
    let state = WatchState::new(&root, &options, Box::new(move |set| sets.send(set).unwrap()), shared.clone());
    shared.running.store(true, Ordering::SeqCst);
    let (send, inbox) = mpsc::channel();
    let worker = std::thread::spawn(move || run_worker(state, inbox));
    send.send(WorkerMessage::Event(event(EventKind::Modify(ModifyKind::Any), &[root.join("a.rs")]))).unwrap();
    let set = emitted.recv_timeout(Duration::from_secs(5)).expect("the burst after the 100 ms quick window");
    assert_eq!(set.changed, ["a.rs"]);
    send.send(WorkerMessage::Stop).unwrap();
    worker.join().unwrap();
    assert!(!shared.running.load(Ordering::SeqCst));
}

#[test]
fn ends_when_every_sender_is_gone() {
    let root = temp_dir("worker-hangup");
    let (state, _) = state_for(&root, Duration::from_millis(100));
    let (send, inbox) = mpsc::channel::<WorkerMessage>();
    let worker = std::thread::spawn(move || run_worker(state, inbox));
    drop(send);
    worker.join().unwrap();
}
