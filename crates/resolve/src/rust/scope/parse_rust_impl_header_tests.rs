// codechi:test zut
use super::parse_rust_impl_header::parse_rust_impl_header;

#[test]
fn a_trait_impl_header_with_generics_and_a_where_clause() {
    let h = parse_rust_impl_header(
        "impl<'a, T: Into<U>> From<&'a Handle> for NonNull<Entry> where T: Send {",
    )
    .expect("trait impl");
    assert_eq!(h.trait_name, "From");
    assert_eq!(h.trait_args, ["Handle"]);
    assert_eq!(h.self_ty, "NonNull");
    assert_eq!(h.self_args, ["Entry"]);
    assert_eq!(h.self_text, "NonNull<Entry>");
    assert_eq!(h.params, ["T"]);
}

#[test]
fn a_negative_impl_a_reference_type_and_an_inherent_impl() {
    let h = parse_rust_impl_header("unsafe impl !Send for &mut Cache {}").expect("trait impl");
    assert_eq!(
        (h.trait_name.as_str(), h.self_ty.as_str()),
        ("Send", "Cache")
    );
    let h = parse_rust_impl_header("pub(crate) impl std::ops::Deref for pubgrub::Range<Version> {")
        .expect("trait impl");
    assert_eq!(
        (h.trait_name.as_str(), h.self_ty.as_str()),
        ("Deref", "Range")
    );
    assert_eq!(parse_rust_impl_header("impl<T> Vec<T> {"), None);
}

#[test]
fn review_non_ascii_impl_header_does_not_panic() {
    let parsed =
        std::panic::catch_unwind(|| parse_rust_impl_header("impl Listener for Ready /* Я 🦀 */ {"));
    assert!(
        parsed.is_ok(),
        "a valid impl header must not panic while locating where"
    );
    assert_eq!(parsed.unwrap().expect("trait impl").trait_name, "Listener");
}
