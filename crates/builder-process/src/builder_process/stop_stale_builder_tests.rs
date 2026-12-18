// codechi:test zut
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

#[test]
fn takeover_requires_the_requested_pid_and_exact_executable_name() {
    for (row, expected) in [
        (r#""CCTING.EXE","42","Console""#, true),
        (r#""other-ccting.exe","42","Console""#, false),
        (r#""ccting.exe","420","Console""#, false),
        ("INFO: No tasks are running", false),
    ] {
        assert_eq!(super::stop_stale_builder::matches_image(row.as_bytes(), 42, "ccting.exe"), expected, "{row}");
    }
}
