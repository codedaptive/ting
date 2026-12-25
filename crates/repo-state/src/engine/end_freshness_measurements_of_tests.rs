// codechi:test zit
mod integration {
    use std::sync::{mpsc, Arc, Mutex};
    use super::super::changes_since_index::changes_since_index_with_phases;
    use super::super::changes_since_index_options::ChangesSinceIndexOptions;
    use super::super::measurement_phase::MeasurementPhase;
    use super::super::measurement_stop::MeasurementStop;
    use super::super::measurement_test_lock::probe;
    use super::super::measurement_test_support::{database_of, database_reader, EndMeasurements, LIMIT, LONG};
    use ::index::engine::engine_test_support::built;

    #[test]
    fn end_freshness_measurements_of_stops_only_the_selected_database_and_joins() {
        let _probe = probe();
        let _end = EndMeasurements;
        let (a, _writer_a) = built("measurement-of-a", &[("a.rs", "pub fn a() {}\n")]);
        let (b, _writer_b) = built("measurement-of-b", &[("b.rs", "pub fn b() {}\n")]);
        let mut releases = Vec::new();
        let mut answers = Vec::new();
        let mut callers = Vec::new();
        for root in [&a, &b] {
            let (entered, reached) = mpsc::channel();
            let (release, released) = mpsc::channel();
            let released = Mutex::new(released);
            let hook = Arc::new(move |phase: MeasurementPhase, _: &MeasurementStop| {
                if phase == MeasurementPhase::Hashes {
                    entered.send(()).unwrap();
                    let _ = released.lock().unwrap().recv();
                }
            });
            let (answer, result) = mpsc::channel();
            let root = root.to_path_buf();
            let db = database_of(&root);
            callers.push(std::thread::spawn(move || {
                let options = ChangesSinceIndexOptions { timeout: LONG, ..Default::default() };
                let result = changes_since_index_with_phases(&root, &database_reader(&db), &options, hook);
                answer.send(result).unwrap();
            }));
            reached.recv_timeout(LONG + LIMIT).unwrap();
            releases.push(release);
            answers.push(result);
        }
        let database = database_of(&a);
        let (done, ended) = mpsc::channel();
        let shutdown = std::thread::spawn(move || {
            crate::end_freshness_measurements_of(&database);
            done.send(()).unwrap();
        });
        assert!(matches!(answers[0].recv_timeout(LIMIT).unwrap(), Ok(None)));
        assert!(ended.try_recv().is_err());
        assert!(answers[1].try_recv().is_err());
        releases[0].send(()).unwrap();
        ended.recv_timeout(LIMIT).unwrap();
        shutdown.join().unwrap();
        releases[1].send(()).unwrap();
        assert!(matches!(answers[1].recv_timeout(LONG + LIMIT).unwrap(), Ok(Some(_))));
        for caller in callers { caller.join().unwrap(); }
    }
}
