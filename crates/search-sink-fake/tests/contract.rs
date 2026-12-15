use search_rows::node;
use search_sink_api::{contracts, SearchSink};
use search_sink_fake::{RecordingSearchSink, SinkCall};
use std::path::Path;

#[test]
fn recorded_transactions() {
    let mut sink = RecordingSearchSink::default();
    let db = Path::new("index.db");
    contracts::check(&mut sink, db, false, true, &mut || panic!("unexpected progress"));
    assert_eq!(sink.calls, [
        SinkCall::Rebuild { node_ids: vec![] },
        SinkCall::Rebuild { node_ids: vec![] },
        SinkCall::Begin,
        SinkCall::ReplaceFile { path: "x.rs".into(), node_ids: vec![] },
        SinkCall::RemoveFile { path: "x.rs".into() },
        SinkCall::Commit,
        SinkCall::Begin,
        SinkCall::Stamp { revision: 23 },
        SinkCall::Commit,
        SinkCall::Discard { db_path: db.into() },
    ]);
}

#[test]
fn rebuild_with_progress_defaults_to_one_rebuild_and_never_calls_progress() {
    let mut sink = RecordingSearchSink::default();
    let nodes = [node("n1", "f", "a.ts"), node("n2", "f", "a.ts")];
    sink.rebuild_with_progress(&nodes, &mut || panic!("unexpected progress")).unwrap();
    assert_eq!(sink.calls, [SinkCall::Rebuild { node_ids: vec!["n1".into(), "n2".into()] }]);
}

#[test]
fn refused_writes() {
    let mut sink = RecordingSearchSink { failing: true, stamp: Some(7), ..Default::default() };
    assert!(sink.begin().is_err());
    assert!(sink.stamp(11).is_err());
    assert!(sink.stamped().is_err());
    assert_eq!(sink.calls, [SinkCall::Begin, SinkCall::Stamp { revision: 11 }]);
    sink.failing = false;
    assert_eq!(sink.stamped().unwrap(), Some(7));
}
