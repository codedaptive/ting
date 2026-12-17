// codechi:test zut
use super::line_end::line_end;

#[test]
fn each_line_ends_at_its_newline_and_the_last_at_the_length() {
    // 4fdda779 callback-synthesizer.ts:2353-2361.
    let src = "a\nbb\nc";
    assert_eq!(line_end(src, 0), 1);
    assert_eq!(line_end(src, 1), 4);
    assert_eq!(line_end(src, 2), 6);
    assert_eq!(line_end(src, 5), 6);
}
