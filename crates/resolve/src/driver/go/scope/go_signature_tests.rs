// codechi:test zut
use super::go_signature;

#[test]
fn a_named_function_with_a_body() {
    // Fork name-matcher.ts:3545-3592.
    assert_eq!(go_signature("func f(a int) {}", 4), Some((vec![(7, 12)], 14)));
}

#[test]
fn a_method_with_receiver_parameters_and_results() {
    let code = "func (r *T) Run(x int) (int, error) {";
    assert_eq!(go_signature(code, 4), Some((vec![(6, 10), (16, 21), (24, 34)], 36)));
}

#[test]
fn type_parameters_are_not_a_parameter_list() {
    assert_eq!(go_signature("func Map[T any](x T) {", 4), Some((vec![(16, 19)], 21)));
}

#[test]
fn a_struct_result_brace_is_not_the_body() {
    assert_eq!(go_signature("func f() struct{ a int } {", 4), Some((vec![(7, 7)], 25)));
}

#[test]
fn a_function_type_has_no_body() {
    assert_eq!(go_signature("func(int) string\n", 4), None);
    assert_eq!(go_signature("func(int), y {", 4), None);
}
