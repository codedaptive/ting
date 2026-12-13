use super::comments::comment_or_string_end;
use super::units::{unit_at, DOLLAR, LBRACE};
use super::words::lower_slice;

/// A conditional compiler directive group, from its `{$IF…}`, `{$IFDEF…}`, `{$IFNDEF…}` or `{$IFOPT…}` to its
/// `{$ENDIF}` or `{$IFEND}`. `bounds` holds the `[start, end)` offsets of the group's own directives in order, its
/// `{$ELSE}`s and `{$ELSEIF…}`s between, so branch `b` runs from `bounds[2b + 1]` to `bounds[2b + 2]`; `nested[b]`
/// says whether another group sits in that branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConditionalGroup {
    pub(crate) bounds: Vec<usize>,
    pub(crate) nested: Vec<bool>,
}

/// What a `{$…}` directive does to a conditional.
#[derive(PartialEq)]
enum Kind {
    None,
    Open,
    Else,
    Close,
}

/// Every closed conditional group in `s`, innermost first (in the order their closing directives come). Directives
/// in strings and comments don't count, nor do `(*$…*)` ones, which the grammar reads as comments. A group never
/// closed is left out, and an `{$ELSE}` or `{$ENDIF}` with no group open is ignored.
pub(crate) fn conditional_groups(s: &[u16]) -> Vec<ConditionalGroup> {
    let mut groups = Vec::new();
    let mut open: Vec<ConditionalGroup> = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let Some(k) = comment_or_string_end(s, i) else {
            i += 1;
            continue;
        };
        if s[i] == LBRACE && unit_at(s, i + 1) == DOLLAR {
            match conditional_kind(s, i) {
                Kind::Open => {
                    if let Some(top) = open.last_mut() {
                        if let Some(last) = top.nested.last_mut() {
                            *last = true;
                        }
                    }
                    open.push(ConditionalGroup { bounds: vec![i, k], nested: vec![false] });
                }
                Kind::Else => {
                    if let Some(top) = open.last_mut() {
                        top.bounds.extend([i, k]);
                        top.nested.push(false);
                    }
                }
                Kind::Close => {
                    if let Some(mut top) = open.pop() {
                        top.bounds.extend([i, k]);
                        groups.push(top);
                    }
                }
                Kind::None => {}
            }
        }
        i = k;
    }
    groups
}

/// What the `{$…}` directive at `i` does: its name is the ASCII letters after the `$`, compared without case.
fn conditional_kind(s: &[u16], i: usize) -> Kind {
    let mut j = i + 2;
    while j < s.len() && (97..=122).contains(&(s[j] | 32)) {
        j += 1;
    }
    match lower_slice(s, i + 2, j).as_str() {
        "if" | "ifdef" | "ifndef" | "ifopt" => Kind::Open,
        "else" | "elseif" => Kind::Else,
        "endif" | "ifend" => Kind::Close,
        _ => Kind::None,
    }
}
