use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_search_rebuild_beside_resolve_forwards_sink_progress", move || {
        let tree = temp_tree("search-rebuild-sink-progress");
        let root = tree.root.join("repo");
        repository(&root);
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        let progress = Arc::new((Mutex::new(Vec::new()), Condvar::new()));
        let mut sink = SinkProgressWaiter {
            progress: Arc::clone(&progress),
            every_wait_met: false,
            calls: RecordingSearchSink::default(),
        };
        let options = IndexOptions { resolve: false, ..IndexOptions::default() };
        let result = index_repo(&root, &store, &options, &mut sink, &mut |report| {
            let (log, signal) = &*progress;
            log.lock().unwrap().push(report.clone());
            signal.notify_one();
        }, None).unwrap();

        assert!(result.success && result.warnings.is_empty(), "{result:?}");
        let node_ids = store_nodes(&store).unwrap().into_iter().map(|node| node.id).collect();
        assert_eq!(sink.calls.calls, [
            SinkCall::Rebuild { node_ids },
            SinkCall::Begin,
            SinkCall::Stamp { revision: store.content_revision().unwrap() },
            SinkCall::Commit,
        ]);
        assert!(sink.every_wait_met, "sink progress did not reach the index callback");
        let log = progress.0.lock().unwrap();
        let last_real = log.iter().rev().find(|report| report.total > 0 || report.phase == IndexPhase::Scanning);
        assert_eq!(last_real.map(|report| report.phase), Some(IndexPhase::Storing), "progress: {log:?}");
        let mut last_phase = None;
        for report in log.iter() {
            if report.total == 0 && report.phase != IndexPhase::Scanning {
                assert_eq!(Some(report.phase), last_phase, "a pulse repeats the shown phase; progress: {log:?}");
                assert_eq!(report.current, 0);
                assert_eq!(report.current_file, None);
            } else {
                last_phase = Some(report.phase);
            }
        }
    });

    serial_cases(cases);
}
