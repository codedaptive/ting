// codechi:test rit
//! `seen_from`: headers and the site's own files are visible, another source file is not, and a function-local type
//! only inside its function's lines (fork `seenFrom`, `visibleFrom`, `cppFunctionAround`).

use super::seen_from::seen_from;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn ty(qualified: &str, file: &str, line: u32) -> Node {
    node("t", NodeKind::Struct, "T", qualified, file, Language::Cpp, line)
}

#[test]
fn zut_headers_and_own_files_are_seen_other_sources_are_not() {
    let ctx = MemoryContext::default();
    assert!(seen_from(&ty("T", "inc/t.hpp", 1), "a.hpp", "a.cc", 5, &ctx));
    assert!(seen_from(&ty("T", "a.hpp", 1), "a.hpp", "a.cc", 5, &ctx));
    assert!(seen_from(&ty("T", "a.cc", 1), "a.hpp", "a.cc", 5, &ctx));
    assert!(!seen_from(&ty("T", "b.CU", 1), "a.hpp", "a.cc", 5, &ctx));
    assert!(!seen_from(&ty("T", "b.metal", 1), "a.hpp", "a.cc", 5, &ctx));
}

#[test]
fn zut_function_local_type_is_seen_only_inside_the_function() {
    let mut ctx = MemoryContext::default();
    let mut body = node("f", NodeKind::Function, "TEST_F", "ns::TEST_F", "t.hpp", Language::Cpp, 10);
    body.end_line = 20;
    ctx.add_node(body);
    let local = ty("ns::TEST_F::T", "t.hpp", 12);
    assert!(seen_from(&local, "t.hpp", "t.hpp", 15, &ctx));
    assert!(!seen_from(&local, "t.hpp", "t.hpp", 30, &ctx));
    assert!(!seen_from(&local, "u.hpp", "u.hpp", 15, &ctx));
}

#[test]
fn zut_class_nested_type_is_not_local() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("c", NodeKind::Class, "C", "ns::C", "t.hpp", Language::Cpp, 10));
    assert!(seen_from(&ty("ns::C::T", "t.hpp", 12), "u.hpp", "u.hpp", 99, &ctx));
}
