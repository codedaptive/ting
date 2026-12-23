// codechi:test zut
use std::sync::atomic::AtomicBool;
use std::sync::{mpsc, Mutex};

use super::drive_worker::drive_worker;
use super::worker_job_tests::job;
use super::worker_outcome_tests::failed;
use super::{WorkerBuilt, WorkerMessage, WorkerOutcome, WorkerRequest, WorkerReservations};
use ::index::{new_index_result, IndexPhase};

#[derive(Default)]
struct Book(Mutex<Vec<String>>);

impl WorkerReservations for Book {
    fn fit(&self, job: &str, estimate: u64, available: u64) -> bool {
        self.0.lock().unwrap().push(format!("fit {job} {estimate} {available}"));
        false
    }

    fn release(&self, job: &str) {
        self.0.lock().unwrap().push(format!("release {job}"));
    }
}

#[test]
fn drives_one_job_until_done_or_eof() {
    let built = WorkerOutcome::Built { result: WorkerBuilt::from(&new_index_result(3, 0.0)) };
    for (name, cancelled, done, release) in [
        ("built", false, Some(built), true),
        ("failed", true, Some(failed()), false),
        ("eof", true, None, false),
    ] {
        let (send, lines) = mpsc::channel();
        send.send("running 1 test".into()).unwrap();
        send.send(r#"{"type":"progress","progress":{"phase":"parsing","current":1,"total":3}}"#.into()).unwrap();
        send.send(r#"{"type":"reserve","estimate":7,"available":9}"#.into()).unwrap();
        if release {
            send.send(r#"{"type":"release"}"#.into()).unwrap();
        }
        if let Some(outcome) = done.clone() {
            send.send(serde_json::to_string(&WorkerMessage::Done { outcome }).unwrap()).unwrap();
        }
        drop(send);
        let book = Book::default();
        let mut progress = vec![];
        let mut writer = vec![];
        let result = drive_worker(
            job(), lines, &mut writer, &book,
            &mut |p| progress.push((p.phase, p.current, p.total)),
            Some(&AtomicBool::new(cancelled)),
        );
        assert_eq!(result, done, "{name}");
        assert_eq!(progress, [(IndexPhase::Parsing, 1, 3)], "{name}");
        let mut expected = vec![WorkerRequest::Run { job: job() }];
        if cancelled {
            expected.push(WorkerRequest::Stop);
        }
        expected.push(WorkerRequest::Fit { fits: false });
        let requests: Vec<WorkerRequest> = std::str::from_utf8(&writer).unwrap().lines()
            .map(|line| serde_json::from_str(line).unwrap()).collect();
        assert_eq!(requests, expected, "{name}");
        let mut calls = vec!["fit j 7 9", "release j"];
        if release {
            calls.push("release j");
        }
        assert_eq!(book.0.into_inner().unwrap(), calls, "{name}");
    }
}
