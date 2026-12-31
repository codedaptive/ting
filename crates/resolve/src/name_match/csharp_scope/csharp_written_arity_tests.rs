// codechi:test rit
//! Fork `csharpWrittenArity` (`name-matcher.ts:8223-8241`).

use super::csharp_written_arity::csharp_written_arity;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

fn written(line: &str, name: &str, column: u32) -> Option<usize> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.cs", &format!("class A {{\n{line}\n}}\n"));
    let mut r = uref("caller", name, EdgeKind::Instantiates.into(), "a.cs", Language::Csharp, 2);
    r.column = column;
    csharp_written_arity(&r, &ctx, &ExactNameMemo::default())
}

#[test]
fn csharp_written_arity_counts_top_level_type_arguments() {
    assert_eq!(written("var c = new Cache<string, List<int>>();", "Cache", 12), Some(2));
    assert_eq!(written("Func<int, (int a, int b), Dictionary<int, int[]>> f;", "Func", 0), Some(3));
    assert_eq!(written("var l = new List <int>();", "List", 12), Some(1));
}

#[test]
fn csharp_written_arity_without_arguments_is_zero() {
    assert_eq!(written("List x;", "List", 0), Some(0));
    // Searched from the column on: the `List<int>` before it is not this name.
    assert_eq!(written("List<int> a = new List();", "List", 18), Some(0));
    assert_eq!(written("var x = 1;", "List", 0), Some(0));
}

#[test]
fn csharp_written_arity_of_a_dotted_name_reads_its_last_segment() {
    assert_eq!(written("new System.Collections.Generic.List<int>();", "System.Collections.Generic.List", 4), Some(1));
}

#[test]
fn csharp_written_arity_of_an_unclosed_list_is_unknown() {
    assert_eq!(written("var c = new Cache<string,", "Cache", 12), None);
}
