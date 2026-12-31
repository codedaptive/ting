// codechi:test rit
//! `CppTemplateMemo::parameters`: a declaration's template parameters, the same as the unmemoized read.

use std::collections::HashSet;

use super::cpp_template_memo::CppTemplateMemo;
use super::template_parameters_around::template_parameters_around;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_template_memo_answers_as_the_unmemoized_read() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", "template <typename T>\nstruct Box {};\n");
    let holder = node("holder", NodeKind::Struct, "Box", "Box", "a.hpp", Language::Cpp, 2);
    let memo = CppTemplateMemo::default();
    assert_eq!(*memo.parameters(&holder, &ctx), HashSet::from(["T".to_string()]));
    assert_eq!(template_parameters_around(&holder, &ctx), HashSet::from(["T".to_string()]));
}
