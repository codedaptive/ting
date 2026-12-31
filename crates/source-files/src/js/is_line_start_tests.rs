// codechi:test zut
use super::is_line_start;

#[test]
fn is_true_at_the_start_and_after_either_line_ending_unit() {
    let view = b"a\nb\r\nc";
    assert!(is_line_start(view, 0));
    assert!(!is_line_start(view, 1));
    assert!(is_line_start(view, 2));
    assert!(is_line_start(view, 4), "between \\r and \\n, as JavaScript's multiline ^");
    assert!(is_line_start(view, 5));
}
