// codechi:test zut
//! A captured type expression as a simple name.

use super::normalize_inferred_type_name::normalize_inferred_type_name;

#[test]
fn generics_markers_and_qualifiers_drop() {
    assert_eq!(
        normalize_inferred_type_name("Pool<String>").as_deref(),
        Some("Pool")
    );
    assert_eq!(
        normalize_inferred_type_name("DiskStorage.Backend").as_deref(),
        Some("Backend")
    );
    assert_eq!(
        normalize_inferred_type_name("&mut Logger").as_deref(),
        Some("mut Logger")
    );
    assert_eq!(
        normalize_inferred_type_name("*Server").as_deref(),
        Some("Server")
    );
    assert_eq!(
        normalize_inferred_type_name("std::vector<int>").as_deref(),
        Some("vector")
    );
    assert_eq!(
        normalize_inferred_type_name(" Map<K, V> ").as_deref(),
        Some("Map")
    );
}

#[test]
fn nothing_left_or_a_word_that_is_no_type() {
    assert_eq!(normalize_inferred_type_name(""), None);
    assert_eq!(normalize_inferred_type_name("<T>"), None);
    assert_eq!(normalize_inferred_type_name("self"), None);
    assert_eq!(normalize_inferred_type_name("a.nil"), None);
}

#[test]
fn an_angle_without_its_close_stays() {
    assert_eq!(normalize_inferred_type_name("A<B").as_deref(), Some("A<B"));
}
