// codechi:test rit
//! Fork `csharpGlobalUsings` (`name-matcher.ts:8121-8134`).

use std::collections::HashSet;

use super::csharp_global_usings::csharp_global_usings;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

fn set(names: &[&str]) -> HashSet<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Tests/Usings.cs", "global using Tests.Support;\nglobal using static Tests.Assert;\nusing Local;\n");
    ctx.add_file("Perf/Usings.cs", "global using Perf.Support;\n");
    ctx.add_file("Perf/notes.md", "global using Not.Code;\n");
    ctx
}

#[test]
fn csharp_global_usings_of_the_whole_repository() {
    let usings = csharp_global_usings(None, &project(), &ExactNameMemo::default());
    assert_eq!(*usings, set(&["Tests.Support", "Perf.Support"]));
}

#[test]
fn csharp_global_using_on_a_first_line_after_a_byte_order_mark() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Usings.cs", "\u{feff}global using Lib.Support;\n");
    assert_eq!(*csharp_global_usings(None, &ctx, &ExactNameMemo::default()), set(&["Lib.Support"]));
}

#[test]
fn csharp_global_usings_of_one_directory() {
    let usings = csharp_global_usings(Some("Tests"), &project(), &ExactNameMemo::default());
    assert_eq!(*usings, set(&["Tests.Support"]));
}
