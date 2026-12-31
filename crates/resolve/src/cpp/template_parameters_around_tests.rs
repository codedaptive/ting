// codechi:test rit
//! `template_parameters_around`: a declaration's own header and its enclosing class templates' (fork
//! `templateParametersAround`, cpp-type-aliases.ts:494-513).

use std::collections::BTreeSet;

use super::template_parameters_around::template_parameters_around;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

const SOURCE: &str = "template <typename K>\nstruct Outer {\n  template <typename V>\n  struct Inner {\n    V *v;\n  };\n};\n";

fn declared(id: &str, qualified: &str, file: &str, language: Language, start: u32, end: u32) -> Node {
    let mut n = node(id, NodeKind::Struct, qualified.rsplit("::").next().unwrap_or(qualified), qualified, file, language, start);
    n.end_line = end;
    n
}

fn around(ctx: &MemoryContext, n: &Node) -> BTreeSet<String> {
    template_parameters_around(n, ctx).into_iter().collect()
}

#[test]
fn zut_own_header_and_enclosing_class_template() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", SOURCE);
    ctx.add_node(declared("outer", "Outer", "a.hpp", Language::Cpp, 2, 7));
    let inner = declared("inner", "Outer::Inner", "a.hpp", Language::Cpp, 4, 6);
    assert_eq!(around(&ctx, &inner), BTreeSet::from(["K".to_string(), "V".to_string()]));
}

#[test]
fn zut_c_labelled_header_has_its_templates_too() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.h", SOURCE);
    ctx.add_node(declared("outer", "Outer", "a.h", Language::C, 2, 7));
    let inner = declared("inner", "Outer::Inner", "a.h", Language::C, 4, 6);
    assert_eq!(around(&ctx, &inner), BTreeSet::from(["K".to_string(), "V".to_string()]));
}

#[test]
fn zut_enclosing_class_elsewhere_or_not_around_adds_nothing() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", SOURCE);
    ctx.add_node(declared("other_file", "Outer", "b.hpp", Language::Cpp, 2, 7));
    ctx.add_node(declared("not_around", "Outer", "a.hpp", Language::Cpp, 2, 3));
    let inner = declared("inner", "Outer::Inner", "a.hpp", Language::Cpp, 4, 6);
    assert_eq!(around(&ctx, &inner), BTreeSet::from(["V".to_string()]));
}

#[test]
fn zut_unreadable_file_has_no_parameters() {
    let ctx = MemoryContext::default();
    let inner = declared("inner", "Outer::Inner", "a.hpp", Language::Cpp, 4, 6);
    assert!(around(&ctx, &inner).is_empty());
}
