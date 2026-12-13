use server_host_housekeeping::housekeeping::HousekeepingTimer;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

#[test]
fn an_interval_runs_the_pass_again_and_again_until_stop() {
    let (sent, received) = mpsc::channel();
    let sent = Mutex::new(sent);
    let timer = HousekeepingTimer::start(
        Some(Duration::from_millis(1)),
        Arc::new(move || {
            let _ = sent.lock().unwrap().send(());
        }),
    )
    .unwrap();
    received.recv_timeout(Duration::from_secs(3)).unwrap();
    received.recv_timeout(Duration::from_secs(3)).unwrap();
    timer.stop();
    while received.try_recv().is_ok() {}
    assert_eq!(received.try_recv(), Err(mpsc::TryRecvError::Disconnected));
}
