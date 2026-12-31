// codechi:test zut
use super::go_param_names;

fn names(code: &str) -> Vec<(String, usize, String)> {
    go_param_names(code, 0, code.len())
}

fn owned(list: &[(&str, usize, &str)]) -> Vec<(String, usize, String)> {
    list.iter().map(|&(n, at, t)| (n.to_string(), at, t.to_string())).collect()
}

#[test]
fn grouped_names_share_the_next_type() {
    // Fork name-matcher.ts:3599-3629.
    assert_eq!(names("a, b int, c string"), owned(&[("a", 0, "int"), ("b", 3, "int"), ("c", 10, "string")]));
}

#[test]
fn a_list_of_types_declares_nothing() {
    assert_eq!(names("int, pkg.T"), owned(&[]));
}

#[test]
fn a_variadic_parameter_is_a_name() {
    assert_eq!(names("args ...string"), owned(&[("args", 0, "...string")]));
}

#[test]
fn commas_inside_brackets_do_not_split() {
    assert_eq!(
        names("f func(a, b int), m map[string]int"),
        owned(&[("f", 0, "func(a, b int)"), ("m", 18, "map[string]int")])
    );
}
