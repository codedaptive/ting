// codechi:test zut
//! The name a type-parameter item declares.

use super::leading_parameter_name::leading_parameter_name;

#[test]
fn a_plain_name_with_bounds_after_it() {
    assert_eq!(leading_parameter_name("T"), Some("T"));
    assert_eq!(leading_parameter_name(" T: Display + Copy"), Some("T"));
    assert_eq!(leading_parameter_name("T extends Comparable<T>"), Some("T"));
    assert_eq!(leading_parameter_name("B >: A"), Some("B"));
}

#[test]
fn annotations_are_skipped() {
    assert_eq!(leading_parameter_name("@sp(Int, Long) A"), Some("A"));
    assert_eq!(leading_parameter_name(" @NonNull T"), Some("T"));
    assert_eq!(leading_parameter_name("@a.B @C(x) U"), Some("U"));
}

#[test]
fn variance_and_keywords_are_skipped() {
    for (item, name) in [
        ("+A", "A"),
        ("- B", "B"),
        ("out T", "T"),
        ("in U", "U"),
        ("reified R", "R"),
        ("const N: usize", "N"),
        ("typename T", "T"),
        ("'a", "a"),
    ] {
        assert_eq!(leading_parameter_name(item), Some(name), "{item}");
    }
}

#[test]
fn nothing_declarable() {
    assert_eq!(leading_parameter_name(""), None);
    assert_eq!(leading_parameter_name("  "), None);
    assert_eq!(leading_parameter_name("3"), None);
}
