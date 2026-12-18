// codechi:test rit
use std::path::{Path, PathBuf};

use super::search_test_support::store_with;
use super::RecordingSearchSink;
use ::search::search::SearchSink;
use super::SinkCall;

#[test]
fn each_call_is_kept_in_order_with_its_node_ids() {
    let (_dir, store) = store_with("recording-order", &[("a.rs", "pub fn a() {}\n")]);
    let nodes = store.nodes_by_file("a.rs").unwrap();
    let ids: Vec<String> = nodes.iter().map(|n| n.id.clone()).collect();
    let mut sink = RecordingSearchSink::default();
    sink.rebuild(&nodes).unwrap();
    sink.begin().unwrap();
    sink.replace_file("a.rs", &nodes).unwrap();
    sink.remove_file("b.rs").unwrap();
    sink.stamp_content_revision(42).unwrap();
    sink.commit().unwrap();
    sink.discard(Path::new("/x/index.db")).unwrap();
    assert_eq!(
        sink.calls,
        vec![
            SinkCall::Rebuild { node_ids: ids.clone() },
            SinkCall::Begin,
            SinkCall::ReplaceFile { path: "a.rs".into(), node_ids: ids },
            SinkCall::RemoveFile { path: "b.rs".into() },
            SinkCall::Stamp { revision: 42 },
            SinkCall::Commit,
            SinkCall::Discard { db_path: PathBuf::from("/x/index.db") },
        ]
    );
    assert!(sink.keeps_stamp());
    assert_eq!(sink.stamped_content_revision(), Ok(Some(42)));
    assert_eq!(sink.stamped(), Ok(Some(42)), "the stamp it took is the one it answers");
}

#[test]
fn a_failing_sink_records_the_call_and_then_refuses_it() {
    let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
    assert!(sink.begin().is_err());
    assert!(sink.remove_file("a.rs").is_err());
    assert!(sink.stamp_content_revision(7).is_err());
    assert!(sink.stamped().is_err());
    assert!(sink.stamped_content_revision().is_err());
    assert_eq!(
        sink.calls,
        vec![SinkCall::Begin, SinkCall::RemoveFile { path: "a.rs".into() }, SinkCall::Stamp { revision: 7 }]
    );
    assert_eq!(sink.stamp, None, "a refused stamp is not kept");
}
