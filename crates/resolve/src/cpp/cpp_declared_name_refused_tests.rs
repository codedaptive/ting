// codechi:test rit
//! `cpp_declared_name_refused`: a name that is no plain type name and one starting with a template parameter are
//! refused; any other name, qualified, `::`-global or one a macro renames, goes on to lookup.

use super::cpp_declared_name_refused::cpp_declared_name_refused;
use super::cpp_template_memo::CppTemplateMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn holder() -> Node {
    node("holder", NodeKind::Struct, "Box", "Box", "a.h", Language::C, 3)
}

fn refused(ctx: &MemoryContext, name: &str) -> bool {
    cpp_declared_name_refused(name, &holder(), ctx, &CppTemplateMemo::default())
}

#[test]
fn zut_refused_names() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.h", "#define R Real\ntemplate <typename P>\nstruct Box {};\n");
    for name in ["$T", "ns::T$", "ns::", "a::1b", "P", "P::type"] {
        assert!(refused(&ctx, name), "{name}");
    }
}

#[test]
fn zut_plain_name_goes_on_to_lookup() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.h", "#define R Real\ntemplate <typename P>\nstruct Box {};\n");
    assert!(!refused(&ctx, "T"));
    assert!(!refused(&ctx, "Real"));
    assert!(!refused(&ctx, "ns::T"));
    assert!(!refused(&ctx, "::P"));
}
