// codechi:test zut
//! Fork `splitCppTopLevel` / `cppTemplateArgumentsEnd`, as `csharpAncestorNames` uses them (`name-matcher.ts:8299`).

use super::split_base_list::split_base_list;

#[test]
fn csharp_base_list_splits_at_top_level_commas() {
    assert_eq!(split_base_list(" Base<Dictionary<int, T>>, IComparable<T> , IDisposable "), [
        "Base<Dictionary<int, T>>",
        "IComparable<T>",
        "IDisposable"
    ]);
}

#[test]
fn csharp_base_list_keeps_brackets_and_literals_whole() {
    assert_eq!(split_base_list("Base(\"a, b\", 'c'), Func<(int, int)>, Arr[1, 2]"), [
        "Base(\"a, b\", 'c')",
        "Func<(int, int)>",
        "Arr[1, 2]"
    ]);
}

#[test]
fn csharp_base_list_comma_after_a_shift_or_unclosed_angle_splits() {
    assert_eq!(split_base_list("A << B, C"), ["A << B", "C"]);
    assert_eq!(split_base_list("A < B, C"), ["A < B", "C"]);
    assert_eq!(split_base_list("A<B, C"), ["A<B", "C"]);
}

#[test]
fn csharp_base_list_keeps_empty_items_but_not_a_trailing_one() {
    assert_eq!(split_base_list("A,,B,"), ["A", "", "B"]);
    assert!(split_base_list("  ").is_empty());
}
