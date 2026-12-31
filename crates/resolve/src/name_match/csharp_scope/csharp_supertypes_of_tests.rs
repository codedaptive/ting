// codechi:test rit
//! Fork `csharpSupertypesOf` (`name-matcher.ts:7964-7987`).

use super::csharp_supertypes_of::csharp_supertypes_of;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

#[test]
fn csharp_supertypes_are_the_base_list_without_arguments_or_where() {
    let derived = node("d", NodeKind::Class, "Derived", "App::Derived", "d.cs", Language::Csharp, 2);
    let mut ctx = context_of(vec![derived]);
    let source = "namespace App;\npublic class Derived<T>\n  : Base<Dictionary<int, T>>, System.IDisposable\n";
    ctx.add_file("d.cs", &format!("{source}  where T : Thing {{\n}}\n"));
    let names = csharp_supertypes_of("Derived", &ctx, &ExactNameMemo::default());
    assert_eq!(*names, ["Base", "IDisposable"]);
}

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_u2_supertypes_names_boundaries_and_escaping() {
        let nodes = vec![
            node("a", NodeKind::Class, "A.B", "A.B", "a.cs", Language::Csharp, 1),
            node("b", NodeKind::Class, "Other", "Other", "b.cs", Language::Csharp, 1),
        ];
        let mut ctx = context_of(nodes);
        ctx.add_file("a.cs", "class AXB : Wrong; class A.B\n : Right {");
        ctx.add_file("b.cs", "class Other : Second {");
        let memo = ExactNameMemo::default();
        assert_eq!(*csharp_supertypes_of("A.B", &ctx, &memo), ["Right"]);
        assert_eq!(*csharp_supertypes_of("Other", &ctx, &memo), ["Second"]);
    }
}

#[test]
fn csharp_supertypes_join_partial_parts_and_skip_other_languages() {
    let nodes = vec![
        node("p1", NodeKind::Class, "Reader", "Reader", "a.cs", Language::Csharp, 1),
        node("p2", NodeKind::Class, "Reader", "Reader", "b.cs", Language::Csharp, 1),
        node("j", NodeKind::Class, "Reader", "Reader", "c.java", Language::Java, 1),
    ];
    let mut ctx = context_of(nodes);
    ctx.add_file("a.cs", "partial class Reader {\n}\n");
    ctx.add_file("b.cs", "partial class Reader : JsonReader {\n}\n");
    ctx.add_file("c.java", "class Reader : Other {\n}\n");
    assert_eq!(*csharp_supertypes_of("Reader", &ctx, &ExactNameMemo::default()), ["JsonReader"]);
}
