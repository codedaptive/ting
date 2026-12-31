// codechi:test rit
use super::super::ChunkOut;
use super::FromWorker;
use ::shared::{Edge, EdgeKind};
use std::sync::mpsc;

fn chunk_out() -> ChunkOut {
    let mut out = ChunkOut::default();
    out.stats.total = 1;
    out.stats.by_method.insert("exact-match".into(), 1);
    out.edges.push(Edge {
        source: "caller".into(),
        target: "alpha".into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line: Some(2),
        column: Some(5),
        provenance: None,
    });
    out
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_done_and_a_failure_cross_a_thread_intact() {
        let (outbox, receive) = mpsc::channel();
        std::thread::scope(|scope| {
            scope
                .spawn(move || {
                    outbox
                        .send(FromWorker::Done {
                            batch: 5,
                            index: 3,
                            out: chunk_out(),
                        })
                        .unwrap();
                    outbox
                        .send(FromWorker::Failed {
                            worker: 2,
                            batch: 6,
                            index: 4,
                            reason: "disk gone".into(),
                        })
                        .unwrap();
                })
                .join()
                .unwrap();
        });
        assert!(
            matches!(receive.recv(), Ok(FromWorker::Done { batch: 5, index: 3, out }) if out == chunk_out())
        );
        assert!(
            matches!(receive.recv(), Ok(FromWorker::Failed { worker: 2, batch: 6, index: 4, reason }) if reason == "disk gone")
        );
        assert!(receive.recv().is_err());
    }
}
