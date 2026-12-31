// codechi:test rit
//! Fork `csharpDeclarationSource` (`name-matcher.ts:8191-8195`).

use super::csharp_declaration_source::csharp_declaration_source;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn csharp_declaration_source_is_its_lines_past_the_attributes() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.cs", "namespace A;\n[Serializable]\n[Obsolete]\nclass Cache<K, V>\n{\n}\nclass Next {}\n");
    let mut n = node("c", NodeKind::Class, "Cache", "A::Cache", "a.cs", Language::Csharp, 2);
    n.end_line = 6;
    assert_eq!(csharp_declaration_source(&n, &ctx, &ExactNameMemo::default()), "class Cache<K, V>\n{\n}");
}

#[test]
fn csharp_declaration_source_of_an_unreadable_file_is_empty() {
    let n = node("c", NodeKind::Class, "Cache", "Cache", "gone.cs", Language::Csharp, 1);
    assert_eq!(csharp_declaration_source(&n, &MemoryContext::default(), &ExactNameMemo::default()), "");
}
