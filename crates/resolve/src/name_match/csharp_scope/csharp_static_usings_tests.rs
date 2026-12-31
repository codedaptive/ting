// codechi:test rit
//! Fork `csharpStaticUsings` / `csharpProjectStaticUsings` (`name-matcher.ts:7995-8041`). The project files'
//! `<Using … Static="true"/>` are read from a disk listing, which a unit test does not make: with no project root there
//! are none.

use std::collections::HashSet;

use super::csharp_static_usings::csharp_static_usings;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

fn owners(ctx: &MemoryContext, file: &str) -> HashSet<String> {
    (*csharp_static_usings(file, ctx, &ExactNameMemo::default())).clone()
}

fn set(names: &[&str]) -> HashSet<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn csharp_static_usings_are_the_file_own_and_every_global_one() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/Main.cs", "using System;\nusing static A.B.Tools;\n  global using static C.Easing;\n");
    ctx.add_file("lib/Globals.cs", "global using static D.Assert;\nusing static E.Hidden;\n");
    ctx.add_file("lib/Notes.txt", "global using static F.Text;\n");
    assert_eq!(owners(&ctx, "src/Main.cs"), set(&["Tools", "Easing", "Assert"]));
    // Main.cs's `global using static C.Easing;` reaches every file (8014-8018).
    assert_eq!(owners(&ctx, "lib/Globals.cs"), set(&["Assert", "Hidden", "Easing"]));
}

#[test]
fn csharp_static_usings_need_the_static_keyword_and_a_semicolon() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Main.cs", "using A.Tools;\nusing static B.Open\n");
    assert_eq!(owners(&ctx, "Main.cs"), set(&[]));
}

/// JavaScript's `\s` matches a byte-order mark, so a first line after one counts (8001, 8018).
#[test]
fn csharp_static_usings_on_a_first_line_after_a_byte_order_mark() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Main.cs", "\u{feff}using static A.Tools;\n");
    ctx.add_file("Globals.cs", "\u{feff}global using static B.Assert;\n");
    assert_eq!(owners(&ctx, "Main.cs"), set(&["Tools", "Assert"]));
}
