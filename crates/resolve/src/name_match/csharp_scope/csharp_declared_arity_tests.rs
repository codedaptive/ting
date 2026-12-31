// codechi:test rit
//! Fork `csharpDeclaredArity` (`name-matcher.ts:8200-8216`).

use super::csharp_declared_arity::csharp_declared_arity;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

fn arity(source: &str, kind: NodeKind, name: &str, language: Language) -> usize {
    let mut ctx = MemoryContext::default();
    ctx.add_file("t", source);
    let mut n = node("t", kind, name, name, "t", language, 1);
    n.end_line = u32::try_from(source.lines().count()).unwrap();
    csharp_declared_arity(&n, &ctx, &ExactNameMemo::default())
}

#[test]
fn csharp_declared_arity_counts_the_type_parameters() {
    assert_eq!(arity("public class Cache<K, V> {}", NodeKind::Class, "Cache", Language::Csharp), 2);
    assert_eq!(arity("class List {}", NodeKind::Class, "List", Language::Csharp), 0);
    assert_eq!(arity("readonly record struct Pair <T> (T A);", NodeKind::Struct, "Pair", Language::Csharp), 1);
    assert_eq!(arity("interface ICache<in K, out V, W>\n{\n}", NodeKind::Interface, "ICache", Language::Csharp), 3);
}

#[test]
fn csharp_declared_arity_reads_past_attributes_and_the_first_declaration() {
    let source = "[Doc(\"class Box<A, B>\")]\nclass Box\n{\n  // class Box<C>\n}";
    assert_eq!(arity(source, NodeKind::Class, "Box", Language::Csharp), 0);
}

#[test]
fn csharp_declared_arity_of_a_razor_component_counts_typeparam_lines() {
    let source = "@typeparam TItem\n  @typeparam TKey where TKey : notnull\n<p>@typeparams</p>\n<div></div>";
    assert_eq!(arity(source, NodeKind::Component, "Grid", Language::Razor), 2);
    // A first line after a byte-order mark counts, as JavaScript's `\s` matches the mark.
    assert_eq!(arity("\u{feff}@typeparam TItem\n<ul></ul>", NodeKind::Component, "Grid", Language::Razor), 1);
}

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_u2_arity_names_boundaries_and_escaping() {
        let source = "class FooBar<T> {} class Foo<A, B> {}\nclass Other<C> {}";
        assert_eq!(arity(source, NodeKind::Class, "Foo", Language::Csharp), 2);
        assert_eq!(arity(source, NodeKind::Class, "Other", Language::Csharp), 1);
        assert_eq!(arity("class AXB<T> {} class A.B<U, V> {}", NodeKind::Class, "A.B", Language::Csharp), 2);
        assert_eq!(arity("class Fooé<T> {} class Foo<X, Y> {}", NodeKind::Class, "Foo", Language::Csharp), 0);
    }
}

#[test]
fn csharp_declared_arity_is_kept_per_node() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("t", "class List<T> {}");
    let n = node("t", NodeKind::Class, "List", "List", "t", Language::Csharp, 1);
    let memo = ExactNameMemo::default();
    assert_eq!(csharp_declared_arity(&n, &ctx, &memo), 1);
    memo.files.lock().unwrap().clear();
    ctx.add_file("t", "class List {}");
    assert_eq!(csharp_declared_arity(&n, &ctx, &memo), 1);
}
