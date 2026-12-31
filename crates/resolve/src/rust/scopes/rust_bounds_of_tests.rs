// codechi:test zut
//! Sibling unit tests of `rust_bounds_of`: a declared generic parameter yields its non-marker bounds from the item's
//! generics and its where clause. A name no item declares has no bounds at all (`None`), which is not the same as a
//! declared parameter with none (`Some` of nothing).

use super::rust_bounds_of::rust_bounds_of;

#[test]
fn bounds_come_from_the_declaration_and_the_where_clause() {
    let items = [("T: Read + Clone", ""), ("", "T: Send")];
    assert_eq!(
        rust_bounds_of("T", &items),
        Some(vec![
            "Read".to_string(),
            "Clone".to_string(),
            "Send".to_string()
        ])
    );
}

/// Enhanced control: `?Sized` and lifetimes are markers, not bounds a receiver could be typed by.
#[test]
fn maybe_sized_and_lifetime_bounds_are_left_out() {
    let items = [("T: ?Sized + 'static + Debug", "")];
    assert_eq!(rust_bounds_of("T", &items), Some(vec!["Debug".to_string()]));
}

/// Enhanced control: a decoy parameter named `U` that no item declares has no bounds, and is not `Some` of nothing.
#[test]
fn a_name_no_item_declares_has_no_bounds_at_all() {
    let items = [("T: Read", "")];
    assert_eq!(rust_bounds_of("U", &items), None);
}

#[test]
fn a_declared_parameter_with_no_bounds_is_some_of_nothing() {
    let items = [("T", "")];
    assert_eq!(rust_bounds_of("T", &items), Some(vec![]));
}

/// A higher-ranked bound keeps its trait: `for<'a> Fn(&'a u8)` is `Fn(&'a u8)`.
#[test]
fn a_higher_ranked_bound_keeps_its_trait() {
    let items = [("F: for<'a> Fn(&'a u8)", "")];
    assert_eq!(
        rust_bounds_of("F", &items),
        Some(vec!["Fn(&'a u8)".to_string()])
    );
}
