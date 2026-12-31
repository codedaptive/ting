// codechi:test zut
use super::cpp_angle_args_end;

#[test]
fn matches_template_arguments_three_deep() {
    assert_eq!(cpp_angle_args_end(b"<a, b<c<d>>> x", 0), Some(12));
    assert_eq!(cpp_angle_args_end(b"<a<b<c<d>>>>", 0), None);
    assert_eq!(cpp_angle_args_end(b"<a; b>", 0), None);
    assert_eq!(cpp_angle_args_end(b"x<a>", 0), None);
}
