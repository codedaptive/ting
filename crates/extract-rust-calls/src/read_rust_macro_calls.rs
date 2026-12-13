//! `read_rust_macro_calls`: every call shape in a Rust file's macro token trees and `macro_rules!` transcribers.

use ::kernel::textutil::{col16, line_starts};

use super::{
    bracket_depth, find_macro_bodies, group_rust_tokens, lex_rust_tokens, mark_shadowed_matches,
    read_macro_calls,
};

/// Real code nests brackets a few dozen levels deep. The readers recurse once per level and the grouped tree is
/// dropped recursively, so a deeper source is not grouped at all: this bounds the recursion to 256 bracket
/// levels. A reading that still overflows the stack is covered by `kernel::stack`, which the readers check
/// (`read_macro_calls`, `read_chain_root`).
const MAX_BRACKET_DEPTH: usize = 256;

/// The calls read from every macro body in `source`, in source order, named and placed as the kernel names and
/// places calls outside macros. One lexing pass over the text; the file is not parsed again. A source whose
/// brackets nest deeper than `MAX_BRACKET_DEPTH` gives none. Not read, besides what the contract excludes: a
/// parenthesized callee `(f)(x)`, which the kernel names `f`.
pub fn read_rust_macro_calls(source: &str) -> Vec<MacroCall> {
    let mut tokens = lex_rust_tokens(source);
    if bracket_depth(&tokens) > MAX_BRACKET_DEPTH {
        return Vec::new();
    }
    mark_shadowed_matches(source, &mut tokens);
    let tree = group_rust_tokens(tokens);
    let mut bodies = Vec::new();
    find_macro_bodies(source, &tree, &mut bodies);
    let mut calls = Vec::new();
    for body in bodies {
        read_macro_calls(source, body, &mut calls);
    }
    calls.sort_by_key(|(byte, _)| *byte);
    let starts = line_starts(source);
    calls
        .into_iter()
        .map(|(byte, name)| {
            let row = starts.partition_point(|&start| start <= byte) - 1;
            MacroCall {
                name,
                line: row as u32 + 1,
                column: col16(source, &starts, row, byte),
            }
        })
        .collect()
}

/// A call inside a macro's token tree, placed at its head token. `line` is 1-based; `column` counts UTF-16 units
/// from the line start, 0-based.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacroCall {
    pub name: String,
    pub line: u32,
    pub column: u32,
}
