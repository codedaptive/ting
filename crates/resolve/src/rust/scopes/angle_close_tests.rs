// codechi:test zut
use super::angle_close::angle_close;

#[test]
fn nested_angles_close_at_the_outer_bracket() {
    let code = b"f<T: Into<U>>(x)";
    assert_eq!(angle_close(code, 1, code.len()), Some(12));
}

#[test]
fn arrows_close_nothing_and_a_brace_first_is_no_bracket() {
    let code = b"<F: Fn() -> u8>";
    assert_eq!(angle_close(code, 0, code.len()), Some(14));
    assert_eq!(angle_close(b"a < b { c > d }", 2, 15), None);
    assert_eq!(angle_close(b"<T>", 0, 2), None);
}
