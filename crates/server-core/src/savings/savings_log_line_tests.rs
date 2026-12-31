// codechi:test zut
use super::savings_log_line;
use std::path::Path;

#[test]
fn compact_ordered_escaped_record() {
    assert_eq!(
        savings_log_line(0, Path::new("/repo\n"), "node", 5, 0, "a\"b"),
        concat!(r#"{"time":"1970-01-01T00:00:00Z","folder":"/repo\n","verb":"node","output_tokens":5,"baseline_tokens":0,"session":"a\"b"}"#, "\n")
    );
}
