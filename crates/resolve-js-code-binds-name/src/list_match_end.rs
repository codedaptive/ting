//! `list_match_end`: where the fork's parameter-list pattern matches from one `(` (4fdda779 name-matcher.ts:13777-13796,
//! the `param` pattern of localBindingPatterns :14062-14068, with PARAM_BRACE, PARAM_PART and PARAM_MODIFIERS).
//!
//! The fork's pattern leans on look-arounds Rust's `regex` lacks, so it is read here by hand, keeping its language:
//! from a `(` (`(?=\()`) not after `if`, `while`, `for`, `switch` or `with` (the look-behind), earlier parameters
//! (binding, optional type or default, `,`), then the name with its modifiers, optional type, default and the rest of
//! the list, `)`, an optional return type, and `=>` or `{`. The choices are tried in the backtracking regex's order
//! (each repetition longest first, each optional group present first), and the first that reaches the end is the
//! match, so the end is the one JavaScript's `exec` gives. Offsets are bytes.

use std::collections::HashSet;

use crate::chain_ends::chain_ends;
use crate::closes_list::closes_list;
use crate::group_ends::group_ends;
use crate::list_rest_ends::list_rest_ends;
use crate::list_scan::ListScan;
use crate::param_part::param_part;
use resolve_framework_object_literal::skip_js_space as ws;
use shared_text::is_js_whitespace as is_js_space;

/// PARAM_MODIFIERS: a TypeScript parameter property's modifiers (name-matcher.ts:14038).
const MODIFIERS: [&str; 5] = ["public", "private", "protected", "readonly", "override"];
/// The look-behind's heads: a `(` after one opens a condition, not a parameter list.
const CONTROL_HEADS: [&str; 5] = ["if", "while", "for", "switch", "with"];

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// The end of the pattern's match for `name` starting at the `(` at `open`, or `None` where none starts there (a
/// control-flow head's `(`, a call's arguments, a list that does not name `name`). `scan` belongs to `text` and
/// may be shared by every `(` of it, for one `name`.
///
/// Sharing `scan.failed` gives the same ends. `first_end` records a head as failed only after every path from it was
/// tried and none reached an end. Whether a path from a head reaches an end depends only on the text, the head and
/// the name, never on the `(` the walk started from. Each step moves to a later head, so a walk has no cycles. Only
/// failures are kept, never an end, so the first end found from a head not yet failed is the one a fresh walk finds.
pub(crate) fn list_match_end(text: &str, open: usize, name: &str, scan: &mut ListScan) -> Option<usize> {
    if text.as_bytes().get(open) != Some(&b'(') || after_control_head(text, open) {
        return None;
    }
    let ListScan { failed, braces, brackets } = scan;
    let t = text.as_bytes();
    let groups = Groups {
        braces: braces.get_or_insert_with(|| group_ends(t, b'{', b'}')),
        brackets: brackets.get_or_insert_with(|| group_ends(t, b'[', b']')),
    };
    first_end(text, ws(text, open + 1), name, failed, &groups)
}

/// The `group_ends` tables of the text's `{}` and `[]` groups.
struct Groups<'a> {
    braces: &'a [Option<usize>],
    brackets: &'a [Option<usize>],
}

/// `(?<!\b(?:if|while|for|switch|with)\s*)`: a keyword ends right before the blanks before `open`.
fn after_control_head(text: &str, open: usize) -> bool {
    let before = text[..open].trim_end_matches(is_js_space).as_bytes();
    CONTROL_HEADS.iter().any(|head| {
        before.ends_with(head.as_bytes()) && (before.len() == head.len() || !is_word(before[before.len() - head.len() - 1]))
    })
}

/// `(?:EARLIER,\s*)*NAME…` from `head`: the greedy repetition takes one more earlier parameter before it tries the
/// name, so the deepest head is tried first. `failed` keeps the heads that reach no end.
fn first_end(
    text: &str,
    head: usize,
    name: &str,
    failed: &mut HashSet<usize>,
    groups: &Groups,
) -> Option<usize> {
    if failed.contains(&head) {
        return None;
    }
    let found = earlier_parameter_ends(text, head, groups)
        .into_iter()
        .find_map(|next| first_end(text, next, name, failed, groups))
        .or_else(|| {
            named_at(text, head, name)
                .into_iter()
                .find_map(|end| list_rest_ends(text, end).into_iter().find_map(|tail| closes_list(text, tail)))
        });
    if found.is_none() {
        failed.insert(head);
    }
    found
}

/// `(?:(?:public|private|…)\s+)*`: where the name or binding after each run of modifiers starts, most modifiers first.
fn modifier_ends(text: &str, p: usize) -> Vec<usize> {
    let mut ends = chain_ends(text, p, 0, |t, k| {
        let rest = &t[k..];
        let len = MODIFIERS.iter().find(|m| rest.starts_with(*m))?.len();
        let after = ws(t, k + len);
        (after > k + len).then_some(after)
    });
    ends.reverse();
    ends
}

/// `[\w$]+` from `p`, greedy: what follows a binding or the name is never a word character.
fn word_end(t: &[u8], p: usize) -> Option<usize> {
    let len = t[p.min(t.len())..].iter().take_while(|&&b| is_word(b) || b == b'$').count();
    (len > 0).then_some(p + len)
}

/// One earlier parameter and its `,`: where the next parameter starts, past the blanks, in the regex's order.
fn earlier_parameter_ends(text: &str, head: usize, groups: &Groups) -> Vec<usize> {
    let t = text.as_bytes();
    let mut bindings: Vec<usize> = modifier_ends(text, head)
        .into_iter()
        .filter_map(|m| word_end(t, if text[m..].starts_with("...") { m + 3 } else { m }))
        .collect();
    // PARAM_BRACE and PARAM_BRACKET start with their opener; `group_ends` answers at every offset, so read it only there.
    match t.get(head) {
        Some(b'{') => bindings.extend(groups.braces[head]),
        Some(b'[') => bindings.extend(groups.brackets[head]),
        _ => {}
    }
    let mut ends = Vec::new();
    for binding in bindings {
        let q = ws(text, binding);
        let typed = if t.get(q) == Some(&b'?') { ws(text, q + 1) } else { q };
        let mut tails = Vec::new();
        if t.get(typed) == Some(&b':') {
            tails.extend(chain_ends(text, typed + 1, 1, param_part).into_iter().rev());
        }
        if t.get(q) == Some(&b'=') {
            tails.extend(chain_ends(text, q + 1, 1, param_part).into_iter().rev());
        }
        tails.push(q);
        ends.extend(tails.into_iter().filter(|&e| t.get(e) == Some(&b',')).map(|e| ws(text, e + 1)));
    }
    ends
}

/// `PARAM_MODIFIERS NAME(?![\w$])`: where the name ends, for each run of modifiers before it, most modifiers first.
fn named_at(text: &str, head: usize, name: &str) -> Vec<usize> {
    let t = text.as_bytes();
    modifier_ends(text, head)
        .into_iter()
        .filter(|&m| text[m..].starts_with(name))
        .map(|m| m + name.len())
        .filter(|&end| t.get(end).is_none_or(|&b| !is_word(b) && b != b'$'))
        .collect()
}
