// codechi:test rit
//! Fork `isCsharpTypeVisible` (`name-matcher.ts:8148-8159`).

use super::is_csharp_type_visible::is_csharp_type_visible;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn visible(source: &str, name: &str, qualified_name: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.cs", source);
    let r = uref("caller", name, EdgeKind::References.into(), "main.cs", Language::Csharp, 1);
    let n = node("t", NodeKind::Class, name, qualified_name, "t.cs", Language::Csharp, 1);
    is_csharp_type_visible(&n, &r, &ctx, &ExactNameMemo::default())
}

#[test]
fn csharp_type_in_the_global_namespace_is_seen_everywhere() {
    assert!(visible("namespace B;\n", "Task", "Task"));
}

#[test]
fn csharp_type_is_seen_from_its_namespace_and_those_inside_it() {
    assert!(visible("namespace A.Tests;\n", "Task", "A.Tests::Task"));
    assert!(visible("namespace A.Tests.Inner;\n", "Task", "A.Tests::Task"));
    assert!(!visible("namespace A.TestsMore;\n", "Task", "A.Tests::Task"));
    assert!(!visible("namespace A;\n", "Task", "A.Tests::Task"));
}

#[test]
fn csharp_type_is_seen_through_a_using_of_its_namespace() {
    assert!(visible("using A.Tests;\nnamespace B;\n", "Task", "A.Tests::Task"));
    assert!(!visible("using A;\nnamespace B;\n", "Task", "A.Tests::Task"));
}

#[test]
fn csharp_nested_type_is_judged_by_its_outermost_namespace_and_alias_path() {
    assert!(visible("using A;\n", "Inner", "A::Outer::Inner"));
    assert!(visible("using Inner = A.Outer.Inner;\n", "Inner", "A::Outer::Inner"));
    assert!(!visible("using A;\nusing Inner = A.Other.Inner;\n", "Inner", "A::Outer::Inner"));
}
