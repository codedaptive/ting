// codechi:test zut
use super::strip_cpp_template_args;

#[test]
fn drops_every_balanced_group() {
    assert_eq!(strip_cpp_template_args("Base<int>"), "Base");
    assert_eq!(strip_cpp_template_args("ns::Tpl<Foo<int>>"), "ns::Tpl");
    assert_eq!(strip_cpp_template_args("Outer<int>::Inner"), "Outer::Inner");
    assert_eq!(strip_cpp_template_args("Read<int32_t, TYPE_INT32>"), "Read");
    assert_eq!(strip_cpp_template_args(" A <int> "), "A");
}

#[test]
fn passes_a_name_without_a_group_through_untrimmed() {
    assert_eq!(strip_cpp_template_args(" plain "), " plain ");
    assert_eq!(strip_cpp_template_args("a>b"), "a>b");
}
