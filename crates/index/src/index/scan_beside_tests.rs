// codechi:test zut
use std::sync::Mutex;
use std::thread;

use super::scan_beside::scan_beside;
use super::{IndexPhase, IndexProgress};

fn found(current: usize, file: Option<&str>) -> IndexProgress {
    IndexProgress {
        phase: IndexPhase::Scanning,
        current,
        total: 0,
        current_file: file.map(str::to_string),
    }
}

#[test]
fn scan_beside_returns_both_answers_and_forwards_every_scan_report_in_order() {
    let rows: [(&str, Vec<IndexProgress>, Vec<&str>, i32); 3] = [
        ("no reports, no paths", vec![], vec![], 7),
        ("start only", vec![found(0, None)], vec![], -1),
        (
            "start then each file",
            vec![
                found(0, None),
                found(1, Some("b.rs")),
                found(2, Some("a.rs")),
            ],
            vec!["b.rs", "a.rs"],
            42,
        ),
    ];
    for (label, reports, paths, value) in rows {
        let sent = reports.clone();
        let listed: Vec<String> = paths.iter().map(|p| p.to_string()).collect();
        let mut seen = Vec::new();
        let (got_paths, got_value) = scan_beside(
            move |report| {
                sent.iter().for_each(|r| report(r));
                listed
            },
            || value,
            &mut |r| seen.push(r.clone()),
        );
        assert_eq!(got_paths, paths, "row: {label}");
        assert_eq!(got_value, value, "row: {label}");
        assert_eq!(seen, reports, "row: {label}");
    }
}

#[test]
fn scan_beside_scans_on_its_own_thread_while_the_caller_runs_beside_and_takes_the_reports() {
    let caller = thread::current().id();
    let scan_thread = Mutex::new(None);
    let mut report_threads = Vec::new();
    let (_, beside_thread) = scan_beside(
        |report| {
            *scan_thread.lock().unwrap() = Some(thread::current().id());
            report(&found(0, None));
            Vec::new()
        },
        || thread::current().id(),
        &mut |_| report_threads.push(thread::current().id()),
    );
    let scan_thread = scan_thread.into_inner().unwrap().expect("scan ran");
    assert_ne!(scan_thread, caller);
    assert_eq!(beside_thread, caller);
    assert_eq!(report_threads, vec![caller]);
}
