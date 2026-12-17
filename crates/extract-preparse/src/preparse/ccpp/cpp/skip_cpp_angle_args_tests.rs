// codechi:test zut
use super::skip_cpp_angle_args;

#[test]
fn skips_template_arguments_and_rejects_comparisons() {
    assert_eq!(skip_cpp_angle_args(b"<A, B<C>> {", 0), Some(9));
    assert_eq!(skip_cpp_angle_args(b"<sizeof(a < 4)> x", 0), Some(15));
    assert_eq!(skip_cpp_angle_args(b"<F->x> y", 0), Some(6));
    assert_eq!(skip_cpp_angle_args(b"< b; c >", 0), None);
    assert_eq!(skip_cpp_angle_args(b"< b) >", 0), None);
}
