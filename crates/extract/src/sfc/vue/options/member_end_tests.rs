// codechi:test zut
use super::member_end;

#[test]
fn stops_at_the_first_depth_zero_comma() {
    let s = b"{ a(x, y) { return [1, 2] }, b }";
    assert_eq!(member_end(s, 2, 31), Some(27));
    assert_eq!(member_end(s, 29, 31), Some(31), "the last member ends at the object's close");
}

#[test]
fn steps_over_strings_and_comments() {
    let s = b"{ a: ',', // ,\n b: 1 /* , */, c }";
    assert_eq!(member_end(s, 2, 32), Some(8));
    assert_eq!(member_end(s, 9, 32), Some(28));
}

#[test]
fn an_unterminated_string_or_group_is_none() {
    assert_eq!(member_end(b"{ a: 'x }", 2, 8), None);
    assert_eq!(member_end(b"{ a: (x, y", 2, 10), None);
}
