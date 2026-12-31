// codechi:test zit
//! The type parameters written around a declared name.

use super::collect_head_brackets::collect_head_brackets;
use super::declared_parameters::DeclaredParameters;

fn read(head: &str, name: &str) -> Vec<String> {
    let mut names = DeclaredParameters::new();
    collect_head_brackets(head, name, &mut names);
    names.into_keys().collect()
}

#[test]
fn after_the_name_with_space_allowed() {
    assert_eq!(read("struct Stack<Element> {", "Stack"), ["Element"]);
    assert_eq!(read("def f [A, B](x: A)", "f"), ["A", "B"]);
}

#[test]
fn before_the_name_when_detached_from_a_type() {
    assert_eq!(
        read(
            "public static <T extends Comparable<T>> T max(List<T> xs)",
            "max"
        ),
        ["T"]
    );
    assert_eq!(read("fun <T> f(x: T)", "f"), ["T"]);
    assert_eq!(read("(<T> x) f()", "f"), ["T"]);
}

#[test]
fn a_type_arguments_list_is_not_a_parameter_list() {
    assert!(read("Map<String, Foo> index(List<Foo> xs)", "index").is_empty());
}

#[test]
fn a_name_not_in_the_head_reads_nothing() {
    assert!(read("fn other<T>()", "f").is_empty());
}
