//! Hook answers depend on the written syntax, independent of the parser encoding.
use crate::LanguageExtractor;
use extract_base_positions::WalkSource;
use ::tree_sitter::Node;

pub(super) fn compare(
    adapter: &dyn LanguageExtractor,
    path: &str,
    x: Node,
    a: &WalkSource,
    y: Node,
    b: &WalkSource,
) {
    let h = adapter.hooks();
    let body = adapter.body_field();
    assert_eq!(h.is_ambient_function(x, path), h.is_ambient_function(y, path));
    assert_eq!(h.extract_package(x, a), h.extract_package(y, b));
    assert_eq!(h.resolve_name(x, a), h.resolve_name(y, b));
    assert_eq!(h.resolve_body(x, body).map(|n| a.byte_range(n)), h.resolve_body(y, body).map(|n| b.byte_range(n)));
    assert_eq!(h.declaration_wrapper(x).map(|n| a.byte_range(n)), h.declaration_wrapper(y).map(|n| b.byte_range(n)));
    assert_eq!(h.body_docstring(x, a), h.body_docstring(y, b));
    assert_eq!(h.property_name(x, a), h.property_name(y, b));
    assert_eq!(h.classify_class(x), h.classify_class(y));
    assert_eq!(h.classify_method(x), h.classify_method(y));
    assert_eq!(h.classify_method_in(x, a), h.classify_method_in(y, b));
    assert_eq!(h.type_alias_kind(x, a), h.type_alias_kind(y, b));
    assert_eq!(h.receiver_type(x, a), h.receiver_type(y, b));
    assert_eq!(h.class_scope(x, a), h.class_scope(y, b));
    assert_eq!(h.misparsed_function("plain", x, a), h.misparsed_function("plain", y, b));
    assert_eq!(h.bare_call(x, a), h.bare_call(y, b));
    assert_eq!(
        h.member_read(x, x.parent(), a).map(|(s, n)| (s, a.byte_range(n))),
        h.member_read(y, y.parent(), b).map(|(s, n)| (s, b.byte_range(n))),
    );

    let m = adapter.metadata();
    assert_eq!(m.signature(x, a), m.signature(y, b));
    assert_eq!(m.visibility(x), m.visibility(y));
    assert_eq!(m.visibility_in(x, a), m.visibility_in(y, b));
    assert_eq!(m.is_static_in(x, a), m.is_static_in(y, b));
    assert_eq!(m.is_async_in(x, a), m.is_async_in(y, b));
    assert_eq!(m.is_const_in(x, a), m.is_const_in(y, b));
    assert_eq!(m.is_abstract_in(x, a), m.is_abstract_in(y, b));
    assert_eq!(m.is_exported(x, a), m.is_exported(y, b));
    assert_eq!(m.is_async(x), m.is_async(y));
    assert_eq!(m.is_static(x), m.is_static(y));
    assert_eq!(m.is_abstract(x), m.is_abstract(y));
    assert_eq!(m.is_const(x), m.is_const(y));
    assert_eq!(m.return_type(x, a), m.return_type(y, b));
    assert_eq!(m.modifiers(x), m.modifiers(y));
    assert_eq!(m.modifiers_in(x, a), m.modifiers_in(y, b));
    assert_eq!(m.decorators(x, a), m.decorators(y, b));
    assert_eq!(m.type_parameters(x, a), m.type_parameters(y, b));
}
