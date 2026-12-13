//! `wrap_alternative_statements`: pascal-preparse.ts:800-830, with `overlapsRange` (:776-779) and `onOneLine`
//! (:782-788).

use super::conditionals::ConditionalGroup;
use super::statements::Shape;
use super::statements_shape::statements_shape;
use super::units::{CR, LF};
use std::collections::HashMap;

/// Read as one statement each conditional whose branches are alternative statements where the grammar takes just one:
/// after a case label, `then`, `else` or `do` (`label` maps each such group's opening directive to whether a case
/// label's `:` comes before it). Its opening directive becomes `begin`, each `{$ELSE}` a `;`, and its closing
/// directive `end`, or `end;` when its branches end with `;`, all pushed onto `words`. Read together, the branches of
/// one after a case label always broke the arm (`OP_X: begin … end; while … do Inc(N);`). After the others they break
/// only when a branch before the last has no `;` (`then A {$ELSE} B {$ENDIF} else C`), since `then A; B;` parses as
/// it is. A group holding another conditional is left alone, as is one whose branches end in a statement's head
/// (`if … then`) for a body after them, one whose opening directive spans a line break within its first five units,
/// and one whose directives overlap a range in `ranges`.
pub(crate) fn wrap_alternative_statements(
    s: &[u16],
    groups: &[ConditionalGroup],
    label: &HashMap<usize, bool>,
    ranges: &[(usize, usize)],
    words: &mut Vec<(usize, usize, &'static str)>,
) {
    for ConditionalGroup { bounds, nested } in groups {
        let Some(&after_label) = label.get(&bounds[0]) else { continue };
        if nested.len() < 2 || nested.contains(&true) {
            continue;
        }
        let Some(semi) = branches_end_with_semicolon(s, bounds, nested.len(), after_label) else { continue };
        if !on_one_line(s, bounds[0], 5) {
            continue;
        }
        let overlaps = bounds.chunks(2).any(|d| ranges.iter().any(|&(from, to)| from < d[1] && to > d[0]));
        if overlaps {
            continue;
        }
        let last = bounds.len() - 2;
        words.push((bounds[0], bounds[1], "begin"));
        words.extend((2..last).step_by(2).map(|d| (bounds[d], bounds[d + 1], ";")));
        words.push((bounds[last], bounds[last + 1], if semi { "end;" } else { "end" }));
    }
}

/// Whether the last filled branch of the group ends with `;`, or `None` when the group is no alternative statements
/// to wrap: a branch holds no whole statements, fewer than two branches hold code, or (away from a case label) every
/// filled branch before the last ends with `;`, so the branches parse as they are.
fn branches_end_with_semicolon(s: &[u16], bounds: &[usize], branches: usize, after_label: bool) -> Option<bool> {
    let mut filled = 0;
    let mut semi = false;
    let mut breaks = after_label;
    for b in 0..branches {
        match statements_shape(s, bounds[2 * b + 1], bounds[2 * b + 2], !after_label) {
            Shape::Empty => continue,
            Shape::NotStatements => return None,
            shape => {
                if filled > 0 && !semi {
                    breaks = true;
                }
                filled += 1;
                semi = shape == Shape::StatementsSemi;
            }
        }
    }
    (filled >= 2 && breaks).then_some(semi)
}

/// Whether `[at, at + length)` holds no line break, so a word written there keeps every line where it is.
fn on_one_line(s: &[u16], at: usize, length: usize) -> bool {
    s[at..(at + length).min(s.len())].iter().all(|&c| c != LF && c != CR)
}
