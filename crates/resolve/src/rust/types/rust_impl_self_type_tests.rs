// codechi:test zut
use super::rust_impl_self_type;

#[test]
fn nested_arguments_survive_removing_impl_parameters_and_where_clauses() {
    assert_eq!(
        rust_impl_self_type("impl<T> Open for crate::Holder< Box<T> > where T: Send "),
        Some((
            vec!["crate".into()],
            "Holder".into(),
            "Box<T>".into(),
            false
        ))
    );
    assert_eq!(
        rust_impl_self_type("impl<U: Get> Holder< U > "),
        Some((vec![], "Holder".into(), "U".into(), false))
    );
}

#[test]
fn reference_impl_is_distinct_and_non_path_self_is_unread() {
    assert_eq!(
        rust_impl_self_type("impl<'a> Open for &'a mut Cache "),
        Some((vec![], "Cache".into(), String::new(), true))
    );
    assert!(rust_impl_self_type("impl Open for (Cache, Cache)").is_none());
}

/// Where substring: `Somewhere` is a name, not a `where` clause, so the self type keeps its whole name, bare
/// or under a path.
#[test]
fn review_u2_a_self_name_containing_where_is_kept_whole() {
    assert_eq!(
        rust_impl_self_type("impl Somewhere "),
        Some((vec![], "Somewhere".into(), String::new(), false))
    );
    assert_eq!(
        rust_impl_self_type("impl crate::Somewhere "),
        Some((
            vec!["crate".into()],
            "Somewhere".into(),
            String::new(),
            false
        ))
    );
}

/// Control (real where clause): a `where` clause is still cut from the self type.
#[test]
fn review_u2_a_real_where_clause_is_still_cut_control() {
    assert_eq!(
        rust_impl_self_type("impl<T> Holder<T> where T: Clone "),
        Some((vec![], "Holder".into(), "T".into(), false))
    );
}

/// A newline after the trait impl's `for` names `Cache`: the fork's `rustImplSelfType` accepts `for\s+`.
#[test]
fn review_u2_retry_a_trait_impl_for_then_newline_names_its_self_type() {
    assert_eq!(
        rust_impl_self_type("impl Make for\nCache "),
        Some((vec![], "Cache".into(), String::new(), false))
    );
}

/// Retry (B1, tab): `for\tCache` is the same header to the fork's `for\s+`.
#[test]
fn review_u2_retry_a_trait_impl_for_then_tab_names_its_self_type() {
    assert_eq!(
        rust_impl_self_type("impl Make for\tCache "),
        Some((vec![], "Cache".into(), String::new(), false))
    );
}

/// Retry (B1, whitespace before `for`): the trait line ends before `for`, which the fork's `\bfor\s+` still finds.
#[test]
fn review_u2_retry_a_newline_before_for_names_its_self_type() {
    assert_eq!(
        rust_impl_self_type("impl Make\nfor Cache "),
        Some((vec![], "Cache".into(), String::new(), false))
    );
}

/// Generic trait arguments stay on the trait side of `for`: `Make<Cache> for\nHolder` names `Holder`.
#[test]
fn review_u2_retry_a_generic_trait_then_newline_for_names_its_self_type() {
    assert_eq!(
        rust_impl_self_type("impl Make<Cache> for\nHolder "),
        Some((vec![], "Holder".into(), String::new(), false))
    );
}

/// Double-space control: `Make  for Cache` names `Cache`.
#[test]
fn review_u2_retry_a_double_spaced_trait_impl_names_its_self_type_control() {
    assert_eq!(
        rust_impl_self_type("impl Make  for Cache "),
        Some((vec![], "Cache".into(), String::new(), false))
    );
}

/// Retry control (generic self with a real where clause): the where clause is cut, the self type keeps its argument.
#[test]
fn review_u2_retry_a_generic_self_with_a_where_clause_control() {
    assert_eq!(
        rust_impl_self_type("impl<T> Make for Cache<T> where T: Clone "),
        Some((vec![], "Cache".into(), "T".into(), false))
    );
}

/// Retry control (Somewhere): a self name containing `where` is kept whole after a trait's `for`.
#[test]
fn review_u2_retry_a_somewhere_after_for_is_kept_whole_control() {
    assert_eq!(
        rust_impl_self_type("impl Make for Somewhere "),
        Some((vec![], "Somewhere".into(), String::new(), false))
    );
}

/// Retry control (reference): `&'a Cache` after `for` is the reference, and the flag says so.
#[test]
fn review_u2_retry_a_reference_after_for_is_the_by_ref_control() {
    assert_eq!(
        rust_impl_self_type("impl<'a> Make for &'a Cache "),
        Some((vec![], "Cache".into(), String::new(), true))
    );
}
