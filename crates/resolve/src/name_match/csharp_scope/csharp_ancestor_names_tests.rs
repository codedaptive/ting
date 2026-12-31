// codechi:test rit
//! Fork `csharpAncestorNames` (`name-matcher.ts:8281-8318`).

use std::collections::HashSet;

use super::csharp_ancestor_names::csharp_ancestor_names;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

fn set(names: &[&str]) -> HashSet<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

fn hierarchy() -> MemoryContext {
    let nodes = vec![
        node("leaf", NodeKind::Class, "Leaf", "App::Leaf", "leaf.cs", Language::Csharp, 1),
        node("leaf2", NodeKind::Class, "Leaf", "App::Leaf", "leaf2.cs", Language::Csharp, 1),
        node("mid", NodeKind::Class, "Mid", "App::Mid", "mid.cs", Language::Csharp, 2),
        node("base", NodeKind::Class, "Base", "App::Base", "base.cs", Language::Csharp, 1),
    ];
    let mut ctx = context_of(nodes);
    ctx.add_file("leaf.cs", "partial class Leaf\n{\n}\n");
    ctx.add_file("leaf2.cs", "partial class Leaf :\n  Mid,\n  IDisposable\n{\n}\n");
    ctx.add_file("mid.cs", "[Serializable]\nclass Mid : Base<Dictionary<int, string>> where T : Base<T> {\n}\n");
    ctx.add_file("base.cs", "class Base<T> : Mid {\n}\n");
    ctx
}

#[test]
fn csharp_ancestors_walk_every_partial_part_and_level() {
    let names = csharp_ancestor_names("App::Leaf", &hierarchy(), &ExactNameMemo::default());
    assert_eq!(*names, set(&["Mid", "IDisposable", "Base"]));
}

#[test]
fn csharp_ancestors_of_a_type_with_no_base_are_none() {
    let mut ctx = context_of(vec![node("x", NodeKind::Class, "X", "X", "x.cs", Language::Csharp, 1)]);
    ctx.add_file("x.cs", "class X { void M(int a, int b) {} }\n");
    assert!(csharp_ancestor_names("X", &ctx, &ExactNameMemo::default()).is_empty());
}
