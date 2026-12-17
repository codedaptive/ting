// codechi:test rit
//! Fork `csharpTypeArityFits` (`name-matcher.ts:8249-8254`).

use super::csharp_type_arity_fits::csharp_type_arity_fits;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn fits(kind: EdgeKind, line: &str, candidate: &Node, declaration: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.cs", line);
    ctx.add_file(&candidate.file_path, declaration);
    let mut r = uref("caller", "List", kind.into(), "main.cs", Language::Csharp, 1);
    r.column = 0;
    csharp_type_arity_fits(candidate, &r, &ctx, &ExactNameMemo::default())
}

fn class() -> Node {
    node("list", NodeKind::Class, "List", "List", "list.cs", Language::Csharp, 1)
}

#[test]
fn csharp_arity_must_match_for_references_and_instantiations() {
    for kind in [EdgeKind::References, EdgeKind::Instantiates] {
        assert!(!fits(kind, "List<int> x;", &class(), "class List {}"), "{kind:?}");
        assert!(fits(kind, "List<int> x;", &class(), "class List<T> {}"), "{kind:?}");
        assert!(!fits(kind, "List<int, int> x;", &class(), "class List<T> {}"), "{kind:?}");
    }
}

#[test]
fn csharp_arity_is_not_judged_without_written_arguments_or_for_other_references() {
    assert!(fits(EdgeKind::References, "List x;", &class(), "class List<T> {}"));
    assert!(fits(EdgeKind::References, "List<int,", &class(), "class List {}"));
    assert!(fits(EdgeKind::Calls, "List<int>();", &class(), "class List {}"));
    let method = node("m", NodeKind::Method, "List", "A::List", "list.cs", Language::Csharp, 1);
    assert!(fits(EdgeKind::References, "List<int> x;", &method, "void List() {}"));
}

#[test]
fn csharp_arity_of_a_razor_component_is_its_typeparam_lines() {
    let grid = node("grid", NodeKind::Component, "List", "List", "List.razor", Language::Razor, 1);
    assert!(fits(EdgeKind::References, "List<int> x;", &grid, "@typeparam TItem\n<ul></ul>"));
    assert!(!fits(EdgeKind::References, "List<int> x;", &grid, "<ul></ul>"));
    let other = node("vue", NodeKind::Component, "List", "List", "List.vue", Language::Vue, 1);
    assert!(fits(EdgeKind::References, "List<int> x;", &other, "<template></template>"));
}
