// codechi:test zit
//! A declaration's own type parameters, and the memo.

use std::sync::Arc;

use super::declared_type_parameters::declared_type_parameters;
use super::type_parameter_memo::TypeParameterMemo;
use crate::context::MemoryContext;
use crate::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn names(kind: NodeKind, lang: Language, name: &str, text: &str) -> Vec<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("f", text);
    let mut n = node("n", kind, name, name, "f", lang, 1);
    n.end_line = text.lines().count() as u32;
    declared_type_parameters(&n, &ctx, &TypeParameterMemo::default())
        .keys()
        .cloned()
        .collect()
}

#[test]
fn a_rust_function_reads_its_heads_brackets() {
    assert_eq!(
        names(NodeKind::Function, Language::Rust, "f", "fn f<T, U>() {}"),
        ["T", "U"]
    );
}

#[test]
fn a_go_method_reads_its_receiver_and_a_cpp_class_only_its_template_head() {
    assert_eq!(
        names(
            NodeKind::Method,
            Language::Go,
            "Get",
            "func (p *Pool[T]) Get() T {}"
        ),
        ["T"]
    );
    assert!(names(
        NodeKind::Class,
        Language::Cpp,
        "Spec",
        "class Spec<Foo> {};"
    )
    .is_empty());
}

#[test]
fn an_unreadable_file_declares_nothing() {
    let ctx = MemoryContext::default();
    let n = node("n", NodeKind::Function, "f", "f", "gone", Language::Rust, 1);
    assert!(declared_type_parameters(&n, &ctx, &TypeParameterMemo::default()).is_empty());
}

#[test]
fn the_second_read_is_the_memo_until_it_is_cleared() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("f", "fn f<T>() {}");
    let n = node("n", NodeKind::Function, "f", "f", "f", Language::Rust, 1);
    let memo = TypeParameterMemo::default();
    let first = declared_type_parameters(&n, &ctx, &memo);
    assert!(Arc::ptr_eq(
        &first,
        &declared_type_parameters(&n, &ctx, &memo)
    ));
    memo.clear();
    assert!(!Arc::ptr_eq(
        &first,
        &declared_type_parameters(&n, &ctx, &memo)
    ));
}
