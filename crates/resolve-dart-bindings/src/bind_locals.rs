//! `bind_locals`: bind the locals each block declares.

use std::collections::HashSet;

use resolve_dart_blocks::block_end;
use resolve_dart_blocks::Brackets;
use crate::destructurings::destructurings;
use crate::free_words::free_words;
use crate::is_declaration_type::is_declaration_type;
use resolve_dart_blocks::is_type_body;
use crate::pattern_binders::pattern_binders;
use crate::pattern_variables::pattern_variables;
use resolve_dart_lexer::skip_space;
use resolve_dart_lexer::token_before;

/// Binds the locals a block declares, each from its declaration to the block's end (fork `bindLocals`,
/// `dart-local-scope.ts:325-361`): `final x = …`, `var x;`, `Foo<T>? x = …`, `void Function() x = …`, then a
/// pattern's `final x` / `var x` (`case Foo(:final x)`, `if (v case final x?)`), then `final (a, b) = …`. A
/// declaration directly in a class body is a field, and one at the top of the file a library variable: neither
/// binds. `parameter_lists` holds the offsets of the groups `bind_parameters` read as parameter lists.
pub(crate) fn bind_locals(
    code: &[u8],
    b: &Brackets,
    parameter_lists: &HashSet<usize>,
    bind: &mut dyn FnMut(&[u8], usize, usize, bool),
) {
    let mut in_block = |name: &[u8], at: usize, direct: bool| {
        if let Some(end) = block_of(code, b, parameter_lists, at, direct) {
            bind(name, at, end, false);
        }
    };
    for (start, end) in free_words(code) {
        if is_assigned_or_ended(code, end) && is_declaration_type(code, b, token_before(code, start)) {
            in_block(&code[start..end], start, true);
        }
    }
    for (at, start, end) in pattern_variables(code) {
        in_block(&code[start..end], at, false);
    }
    for (at, open, close) in destructurings(code, b) {
        for name in pattern_binders(&code[open + 1..close]) {
            in_block(name, at, true);
        }
    }
}

/// The fork's `(?=\s*(?:=(?![=>])|;))` at `at` (`:344`).
fn is_assigned_or_ended(code: &[u8], at: usize) -> bool {
    let next = skip_space(code, at);
    match code.get(next) {
        Some(b';') => true,
        Some(b'=') => !matches!(code.get(next + 1), Some(b'=' | b'>')),
        _ => false,
    }
}

/// The end of the block a declaration at `at` binds in (the fork's `bindInBlock`, `:335-343`). A statement's own
/// declaration (`direct`) is in the bracket right around it; a pattern's variable is in the block around its `case`
/// or `if`, and a parameter list's `final x` is the parameter, bound where the list is read: none here.
fn block_of(code: &[u8], b: &Brackets, parameter_lists: &HashSet<usize>, at: usize, direct: bool) -> Option<usize> {
    let mut k = b.innermost(code, at);
    while let Some(open) = k.filter(|&open| !direct && code[b.at[open]] != b'{') {
        if parameter_lists.contains(&b.at[open]) {
            return None;
        }
        k = b.parent[open];
    }
    k.filter(|&open| code[b.at[open]] == b'{' && !is_type_body(code, b.at[open])).map(|open| block_end(code, b, open))
}
