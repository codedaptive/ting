// codechi:test zut
//! `strip_cpp_template_arguments`: the fork's examples (cpp-type-aliases.ts:74).

use super::strip_cpp_template_arguments::strip_cpp_template_arguments;

#[test]
fn zut_strip_removes_nested_argument_lists() {
    assert_eq!(strip_cpp_template_arguments("SkipList<const char*, Cmp<int>>::Iterator"), "SkipList::Iterator");
}

#[test]
fn zut_strip_keeps_text_without_arguments_and_drops_a_stray_close() {
    assert_eq!(strip_cpp_template_arguments("typename T = int"), "typename T = int");
    assert_eq!(strip_cpp_template_arguments("a > b"), "a  b");
}
