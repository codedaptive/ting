// codechi:test rit
//! `CppTemplateMemo::clear`: a declaration's parameters are kept from the first read until `clear`.

use std::collections::HashSet;

use super::cpp_template_memo::CppTemplateMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

fn file(text: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", text);
    ctx
}

#[test]
fn zut_template_memo_keeps_the_first_read_until_cleared() {
    let holder = node("holder", NodeKind::Struct, "Box", "Box", "a.hpp", Language::Cpp, 2);
    let mut memo = CppTemplateMemo::default();
    assert_eq!(*memo.parameters(&holder, &file("template <typename T>\nstruct Box {};\n")), HashSet::from(["T".to_string()]));
    // A context whose file changed: the memo still answers from its first read.
    let changed = file("template <typename U>\nstruct Box {};\n");
    assert_eq!(*memo.parameters(&holder, &changed), HashSet::from(["T".to_string()]));
    memo.clear();
    assert!(memo.by_node.borrow().is_empty());
    assert_eq!(*memo.parameters(&holder, &changed), HashSet::from(["U".to_string()]));
}
