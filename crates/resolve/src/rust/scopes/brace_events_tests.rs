// codechi:test zut
use super::brace_events::brace_events;

#[test]
fn each_brace_records_the_block_open_after_it() {
    let (events, open) = brace_events(b"{ { } } }");
    assert_eq!(events, [0, 2, 4, 6, 8]);
    assert_eq!(open, [Some(0), Some(2), Some(0), None, None]);
}
