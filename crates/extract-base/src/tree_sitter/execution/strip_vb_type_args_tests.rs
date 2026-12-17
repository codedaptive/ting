// codechi:test zut
use super::strip_vb_type_args;

#[test]
fn zut_generic_arguments_are_removed_in_any_case() {
    assert_eq!(strip_vb_type_args("List(Of Foo)"), "List");
    assert_eq!(strip_vb_type_args("Dictionary(of String, Integer)"), "Dictionary");
    assert_eq!(strip_vb_type_args("Ns.IBar( OF T).Inner"), "Ns.IBar.Inner");
}

#[test]
fn zut_every_group_is_removed() {
    assert_eq!(strip_vb_type_args("A(Of B)C(Of D)"), "AC");
}

#[test]
fn zut_a_group_closes_at_the_first_parenthesis() {
    assert_eq!(strip_vb_type_args("Outer(Of Inner(Of T))"), "Outer)");
}

#[test]
fn zut_parentheses_without_of_stay() {
    assert_eq!(strip_vb_type_args("Foo()"), "Foo()");
    assert_eq!(strip_vb_type_args("Foo(Offset)"), "Foo(Offset)");
    assert_eq!(strip_vb_type_args("Foo(Of"), "Foo(Of");
    assert_eq!(strip_vb_type_args("Plain"), "Plain");
}
