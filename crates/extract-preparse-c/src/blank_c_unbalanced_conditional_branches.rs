//! `blank_c_unbalanced_conditional_branches`: the fork's `blankCUnbalancedConditionalBranches`.

use extract_preparse_common::mask::mask_comments_and_literals;
use super::branch_shape;
use ::source_model::js::is_js_space;
use ::source_model::js::js_trim;
use ::source_model::js::js_view;
use ::source_model::js::line_ranges;

/// One open `#if` group: its directive lines, whether it is `#if 0`, `#if 0`/`#if 1`, a feature test, and which
/// mark is its `#else`.
struct Group {
    marks: Vec<usize>,
    dead: bool,
    literal: bool,
    positive: bool,
    else_at: Option<usize>,
}

/// Open up a `#if … #endif` group whose branches are not self-contained statements (a branch that begins with
/// `else`, ends with a bare `if (…)` header, or whose braces do not balance; #1729): tree-sitter-c keeps every
/// branch and reads such a group as phantom functions. The group's directive lines are blanked. When every branch
/// balances (and it is no `#if 0`/`#if 1`), all branches stay; otherwise one stays verbatim (the `#else` of a feature
/// test, the first branch otherwise, the live one of `#if 0`/`#if 1`) and the rest become spaces. Groups are read
/// innermost first on the masked lines; newlines and `\r` stay. It edits directive lines, so the C pipeline runs it
/// after `restore_directive_lines`. C only.
pub(crate) fn blank_c_unbalanced_conditional_branches(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    if !units.contains(&u16::from(b'#')) {
        return out;
    }
    let raw_view = js_view(units);
    let mut masked = js_view(&mask_comments_and_literals(units));
    let ranges = line_ranges(&raw_view);
    let strip_cr = |l: &[u8]| l.strip_suffix(b"\r").unwrap_or(l).to_vec();
    let (mut directive, mut continued) = (vec![false; ranges.len()], vec![false; ranges.len()]);
    let mut stack: Vec<Group> = Vec::new();
    let mut continuation = false;
    for i in 0..ranges.len() {
        let (s, e) = ranges[i];
        let line = strip_cr(&masked[s..e]);
        let is_directive = continuation || line.iter().find(|&&b| b != b' ' && b != b'\t') == Some(&b'#');
        directive[i] = is_directive;
        continued[i] = continuation;
        let was_continuation = continuation;
        let raw = strip_cr(&raw_view[s..e]);
        let trailing = raw.iter().rev().take_while(|&&b| is_js_space(b)).count();
        continuation = is_directive && raw[..raw.len() - trailing].ends_with(b"\\");
        if !is_directive || was_continuation {
            continue;
        }
        let name = directive_word(&line);
        if let Some(kind) = [&b"if"[..], b"ifdef", b"ifndef"].into_iter().find(|k| name == *k) {
            let Some(cond) = condition(&line) else { continue };
            let starts_digit = |d: u8| cond.first() == Some(&d) && cond.get(1).is_none_or(|&b| !(b.is_ascii_alphanumeric() || b == b'_'));
            let dead = kind == b"if" && starts_digit(b'0');
            let live = kind == b"if" && starts_digit(b'1');
            let positive = kind == b"ifdef" || (kind == b"if" && !dead && !live && cond.first() != Some(&b'!'));
            stack.push(Group { marks: vec![i], dead, literal: dead || live, positive, else_at: None });
            continue;
        }
        let Some(top) = stack.last_mut() else { continue };
        if name == b"elif" || name == b"else" {
            if name == b"else" {
                top.else_at = Some(top.marks.len());
            }
            top.marks.push(i);
            continue;
        }
        if name != b"endif" {
            continue;
        }
        let Some(mut group) = stack.pop() else { continue };
        group.marks.push(i);
        let keep = if group.dead { 1 } else { group.else_at.filter(|&k| group.positive && k > 0).unwrap_or(0) };
        if keep >= group.marks.len() - 1 {
            continue;
        }
        let (mut damaged, mut balanced) = (false, true);
        for b in 0..group.marks.len() - 1 {
            let body: Vec<Vec<u8>> = (group.marks[b] + 1..group.marks[b + 1])
                .filter(|&k| !directive[k])
                .map(|k| js_trim(&strip_cr(&masked[ranges[k].0..ranges[k].1])).to_vec())
                .filter(|c| !c.is_empty())
                .collect();
            let (d, bal) = branch_shape(&body);
            damaged |= d;
            balanced &= bal;
        }
        if !damaged {
            continue;
        }
        let keep_all = balanced && !group.literal;
        let mut blank_line = |k: usize| {
            let (s, e) = ranges[k];
            out[s..e].iter_mut().filter(|u| **u != u16::from(b'\r')).for_each(|u| *u = u16::from(b' '));
            masked[s..e].iter_mut().filter(|u| **u != b'\r').for_each(|u| *u = b' ');
        };
        for b in 0..group.marks.len() - 1 {
            let (from, to) = (group.marks[b], group.marks[b + 1]);
            let mut k = from;
            while k < to && (k == from || continued[k]) {
                blank_line(k);
                k += 1;
            }
            if b != keep && !keep_all {
                (from + 1..to).for_each(&mut blank_line);
            }
        }
        blank_line(i);
    }
    out
}

/// The word after `#` and its blanks (`\w` run), empty when none.
fn directive_word(line: &[u8]) -> &[u8] {
    let hash = line.iter().position(|&b| b == b'#').unwrap_or(line.len());
    let rest = &line[(hash + 1).min(line.len())..];
    let rest = &rest[rest.iter().take_while(|&&b| b == b' ' || b == b'\t').count()..];
    &rest[..rest.iter().take_while(|&&b| b.is_ascii_alphanumeric() || b == b'_').count()]
}

/// `[ \t]*(.*)$` after the `#if` word, trimmed: None when the rest holds a `\r` (`.` does not match it).
fn condition(line: &[u8]) -> Option<Vec<u8>> {
    let name = directive_word(line);
    let at = name.as_ptr() as usize - line.as_ptr() as usize + name.len();
    let rest = &line[at..];
    (!rest.contains(&b'\r')).then(|| js_trim(rest).to_vec())
}
