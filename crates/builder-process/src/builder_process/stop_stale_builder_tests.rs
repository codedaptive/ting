use super::stop_stale_builder::holder_record;

#[test]
fn only_a_different_process_can_be_a_stop_target() {
    for (raw, expected) in [
        (r#"{"pid":42,"startTime":"earlier"}"#, Some((42, Some("earlier".into())))),
        (r#"{"pid":42,"startTime":null}"#, Some((42, None))),
        (r#"{"pid":41}"#, None),
        (r#"{"pid":0}"#, None),
        (r#"{"pid":-1}"#, None),
        (r#"{"pid":4294967338}"#, None),
    ] {
        assert_eq!(holder_record(raw, 41), expected, "{raw}");
    }
}
