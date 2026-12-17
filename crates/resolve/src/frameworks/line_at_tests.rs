// codechi:test zut
use super::line_at::line_at;

// Fork express.ts:104,213,250 and java.ts:254,303,463,494: `safe.slice(0, at).split('\n').length`.
#[test]
fn zut_line_is_one_plus_newlines_before_the_offset() {
    let text = "a\nb🙂\n\nc";
    assert_eq!(line_at(text, 0), 1);
    assert_eq!(line_at(text, 1), 1);
    assert_eq!(line_at(text, 2), 2);
    assert_eq!(line_at(text, 8), 3);
    assert_eq!(line_at(text, 9), 4);
    assert_eq!(line_at(text, 100), 4);
}
