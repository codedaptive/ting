use super::comments::comment_or_string_end;
use super::conditionals::ConditionalGroup;
use super::words::{is_ident_start, lower_slice, word_end};

/// For every conditional (holding no conditional of its own) whose branches each leave blocks open for the code after
/// it to close, push ranges onto `ranges`. When the branches all leave the same number of `begin`s open, the `begin`s
/// each branch after the first leaves open are ranged: read together, they would open that many blocks more than the
/// code closes, and a branch's statements can sit in the first branch's block, as the graph doesn't read nesting. When
/// each opens one body, some with `asm` and some with `begin` (an assembler and a Pascal version of a routine sharing
/// one `end`), each assembler branch is ranged whole, so the Pascal one is the body; the graph reads nothing in
/// assembler.
pub(crate) fn blank_duplicate_begins(s: &[u16], groups: &[ConditionalGroup], ranges: &mut Vec<(usize, usize)>) {
    for ConditionalGroup { bounds, nested } in groups {
        if nested.len() < 2 || nested.contains(&true) {
            continue;
        }
        let Some(open) = branches_open(s, bounds, nested.len()) else { continue };
        let kinds = |kind: Opener| open.iter().filter(|o| o.iter().all(|&(_, k)| k == kind)).count();
        let (begins, asms) = (kinds(Opener::Begin), kinds(Opener::Asm));
        if begins == open.len() && open.iter().all(|o| o.len() == open[0].len()) {
            ranges.extend(open[1..].iter().flatten().map(|&(at, _)| (at, at + 5)));
        } else if open.iter().all(|o| o.len() == 1) && asms > 0 && begins > 0 && begins + asms == open.len() {
            let mut kept = false;
            for (b, o) in open.iter().enumerate() {
                let (at, kind) = o[0];
                if kind == Opener::Asm {
                    ranges.push((bounds[2 * b + 1], bounds[2 * b + 2]));
                } else if kept {
                    ranges.push((at, at + 5));
                } else {
                    kept = true;
                }
            }
        }
    }
}

/// The blocks each of a group's `branches` leaves open, or `None` when one leaves none open or closes one it didn't
/// open.
fn branches_open(s: &[u16], bounds: &[usize], branches: usize) -> Option<Vec<Vec<(usize, Opener)>>> {
    (0..branches).map(|b| open_blocks(s, bounds[2 * b + 1], bounds[2 * b + 2]).filter(|blocks| !blocks.is_empty())).collect()
}

/// The kind of block an opener starts: the fork's OPEN_BEGIN, OPEN_ASM and OPEN_OTHER (`try`, `case`, `record`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Opener {
    Begin,
    Asm,
    Other,
}

/// The blocks the code from `from` to `to` leaves open, in order, each as its opener's offset and kind, or `None` when
/// it closes a block it didn't open.
pub(crate) fn open_blocks(s: &[u16], from: usize, to: usize) -> Option<Vec<(usize, Opener)>> {
    let mut open = Vec::new();
    let mut i = from;
    while i < to {
        if let Some(k) = comment_or_string_end(s, i) {
            i = k;
            continue;
        }
        if !is_ident_start(s[i]) {
            i += 1;
            continue;
        }
        let e = word_end(s, i + 1);
        if (3..=6).contains(&(e - i)) {
            match lower_slice(s, i, e).as_str() {
                "end" => {
                    open.pop()?;
                }
                "begin" => open.push((i, Opener::Begin)),
                "asm" => open.push((i, Opener::Asm)),
                "try" | "case" | "record" => open.push((i, Opener::Other)),
                _ => {}
            }
        }
        i = e;
    }
    Some(open)
}

/// Whether the code from `from` to `to` holds a `begin` or an `asm` outside strings and comments: a body, or a part of
/// one.
pub(crate) fn holds_block(s: &[u16], from: usize, to: usize) -> bool {
    let mut i = from;
    while i < to {
        if let Some(k) = comment_or_string_end(s, i) {
            i = k;
            continue;
        }
        if !is_ident_start(s[i]) {
            i += 1;
            continue;
        }
        let e = word_end(s, i + 1);
        if (e - i == 3 || e - i == 5) && matches!(lower_slice(s, i, e).as_str(), "begin" | "asm") {
            return true;
        }
        i = e;
    }
    false
}
