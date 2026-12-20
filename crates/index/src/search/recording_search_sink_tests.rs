// codechi:test rit
use super::RecordingSearchSink;
use ::search::search::SearchSink;
use super::SinkCall;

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
