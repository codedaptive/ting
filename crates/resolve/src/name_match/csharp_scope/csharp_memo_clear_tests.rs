// codechi:test rit
//! `CsharpMemo::clear` forgets every C# answer, so they are worked out again from the files as they are now.

use super::csharp_static_usings::csharp_static_usings;
use super::csharp_supertypes_of::csharp_supertypes_of;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

#[test]
fn csharp_cleared_memo_works_out_answers_again() {
    let mut ctx = context_of(vec![node("a", NodeKind::Class, "A", "A", "a.cs", Language::Csharp, 1)]);
    ctx.add_file("a.cs", "using static First;\nclass A : One {}\n");
    let memo = ExactNameMemo::default();
    assert!(csharp_static_usings("a.cs", &ctx, &memo).contains("First"));
    assert_eq!(*csharp_supertypes_of("A", &ctx, &memo), ["One"]);
    ctx.add_file("a.cs", "using static Second;\nclass A : Two {}\n");
    memo.clear();
    assert!(csharp_static_usings("a.cs", &ctx, &memo).contains("Second"));
    assert_eq!(*csharp_supertypes_of("A", &ctx, &memo), ["Two"]);
}

#[test]
fn csharp_memo_keeps_answers_until_cleared() {
    let mut ctx = context_of(vec![node("a", NodeKind::Class, "A", "A", "a.cs", Language::Csharp, 1)]);
    ctx.add_file("a.cs", "class A : One {}\n");
    let memo = ExactNameMemo::default();
    assert_eq!(*csharp_supertypes_of("A", &ctx, &memo), ["One"]);
    memo.files.lock().unwrap().clear();
    ctx.add_file("a.cs", "class A : Two {}\n");
    assert_eq!(*csharp_supertypes_of("A", &ctx, &memo), ["One"]);
}
