use resolve_base_model::context::MemoryContext;
use resolve_cpp_syntax::*;

#[test]
fn qualified_names_end_at_global_scope() {
    assert_eq!(cpp_parent_scope("A::B"), "A");
    assert_eq!(cpp_parent_scope("A"), "");
    assert_eq!(cpp_scopes_within("A::B"), ["A::B", "A", ""]);
    assert_eq!(cpp_scopes_within(""), [""]);
    assert_eq!(cpp_type_segments("const ns::Foo<T>&"), Some((vec!["ns".into(), "Foo".into()], false)));
    assert_eq!(cpp_type_segments("::Foo"), Some((vec!["Foo".into()], true)));
    assert!(cpp_type_segments("a.b").is_none());
    assert!(cpp_usings_in("missing", &MemoryContext::default()).is_empty());
}

#[test]
fn templates_keep_internal_commas() {
    assert_eq!(split_cpp_top_level(""), [""]);
    assert_eq!(split_cpp_top_level("x>, A<B,C>,z"), ["x>", " A<B,C>", "z"]);
    assert_eq!(strip_cpp_template_arguments("X<A<B>>::Y>"), "X::Y");
}
