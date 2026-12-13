use super::body::holds_body;
use super::branches::holds_block;
use super::comments::{comment_or_string_end, is_comment_start};
use super::conditionals::ConditionalGroup;
use super::units::{is_space, LBRACKET, LPAREN, RBRACKET, RPAREN, SEMI};
use super::words::lower_word_at;
use std::collections::HashMap;

/// A routine header's rest after its parameters, or a hint after it (`message WM_SIZE;`), longer than this is not one.
pub(crate) const MAX_HEADER_PART_LENGTH: usize = 500;

/// The hints a routine's header can carry after its `;`: the grammar's procedure attributes.
const ROUTINE_HINTS: &[&str] = &[
    "static",
    "virtual",
    "dynamic",
    "abstract",
    "override",
    "overload",
    "reintroduce",
    "inline",
    "stdcall",
    "cdecl",
    "pascal",
    "register",
    "safecall",
    "assembler",
    "noreturn",
    "local",
    "far",
    "near",
    "default",
    "nodefault",
    "deprecated",
    "experimental",
    "message",
    "platform",
    "unimplemented",
    "cppdecl",
    "cvar",
    "mwpascal",
    "nostackframe",
    "interrupt",
    "iocheck",
    "hardfloat",
    "softfloat",
    "ms_abi_default",
    "ms_abi_cdecl",
    "saveregisters",
    "sysv_abi_default",
    "sysv_abi_cdecl",
    "vectorcall",
    "varargs",
    "winapi",
    "public",
    "export",
    "alias",
    "dispid",
];

/// From `i`, the index after a routine header's `;`, push the directives of each conditional that follows the header,
/// past the hints it carries (`overload;`, `inline;`), onto `ranges`, unless every branch of the conditional holds a
/// whole body: the one conditional the grammar reads there. When the conditional holds no block at all (only locals
/// or hints), the scan goes on in its first branch, now plain code, so a conditional nested at its start comes right
/// after the header too.
pub(crate) fn blank_conditionals_after_header(
    s: &[u16],
    mut i: usize,
    group_at: &HashMap<usize, &ConditionalGroup>,
    ranges: &mut Vec<(usize, usize)>,
) {
    loop {
        i = skip_trivia_to_group(s, i, group_at);
        if let Some(group) = group_at.get(&i) {
            let bounds = &group.bounds;
            let bodies = (1..bounds.len() - 1).step_by(2).all(|b| holds_body(s, bounds[b], bounds[b + 1]));
            if bodies {
                return; // the grammar reads these
            }
            ranges.extend(bounds.chunks(2).map(|d| (d[0], d[1])));
            let last = bounds.len() - 1;
            i = if holds_block(s, bounds[1], bounds[last - 1]) { bounds[last] } else { bounds[1] };
            continue;
        }
        if !ROUTINE_HINTS.contains(&lower_word_at(s, i).as_str()) {
            return;
        }
        match semicolon_end(s, i, MAX_HEADER_PART_LENGTH) {
            Some(end) => i = end,
            None => return,
        }
    }
}

/// The index of the first unit from `i` that is neither whitespace nor in a comment, stopping at a conditional
/// group's opening directive.
fn skip_trivia_to_group(s: &[u16], mut i: usize, group_at: &HashMap<usize, &ConditionalGroup>) -> usize {
    while i < s.len() {
        if is_space(s[i]) {
            i += 1;
        } else if is_comment_start(s, i) && !group_at.contains_key(&i) {
            i = comment_or_string_end(s, i).unwrap_or(s.len());
        } else {
            break;
        }
    }
    i
}

/// The index after the first `;` from `i` outside parentheses and brackets (strings and comments skipped), or `None`
/// when none starts within `max` units of `i`.
pub(crate) fn semicolon_end(s: &[u16], mut i: usize, max: usize) -> Option<usize> {
    let limit = s.len().min(i + max);
    let mut depth = 0i32;
    while i < limit {
        if let Some(k) = comment_or_string_end(s, i) {
            i = k;
            continue;
        }
        match s[i] {
            LPAREN | LBRACKET => depth += 1,
            RPAREN | RBRACKET => depth -= 1,
            SEMI if depth <= 0 => return Some(i + 1),
            _ => {}
        }
        i += 1;
    }
    None
}
