// codechi:test zut
use super::is_comment_start::is_comment_start;

fn starts(s: &str) -> bool {
    is_comment_start(&s.encode_utf16().collect::<Vec<u16>>(), 0)
}

#[test]
fn the_three_comment_openers_start_one() {
    assert!(starts("{x}"));
    assert!(starts("(*x*)"));
    assert!(starts("//x"));
}

#[test]
fn strings_and_lone_openers_do_not() {
    assert!(!starts("'x'"));
    assert!(!starts("(x"));
    assert!(!starts("/x"));
    assert!(!starts(""));
}
