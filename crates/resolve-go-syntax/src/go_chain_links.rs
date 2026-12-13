//! `go_chain_links`: the operand, selectors, assertions, calls and indexes of a Go expression.

use crate::go_closing_bracket::go_closing_bracket;
use resolve_go_packages::is_go_ident_byte;
use crate::go_chain_link::GoChainLink;
use crate::go_chain_link_kind::GoChainLinkKind;

/// The links of the Go expression starting at byte `start` of `text`, and the offset reading stopped at (fork
/// `goChainLinks` and its `end.at`, `src/resolution/name-matcher.ts:26648-26707`): its operand (a name or a
/// parenthesized expression), then each selector, type assertion, call and index. A line break ends it, except right
/// after a `.`, where Go inserts no semicolon. A call or index whose brackets do not close is still a link, with no
/// text. With `composite`, a composite literal's braces right after a type (`GitOracle{}`, `query.Card{…}`,
/// `List[int]{}`) are a link too.
pub fn go_chain_links(text: &str, start: usize, composite: bool) -> (Vec<GoChainLink>, usize) {
    let bytes = text.as_bytes();
    let mut links = Vec::new();
    let mut i = start;
    let operand = if bytes.get(i) == Some(&b'(') { group(text, &mut i) } else { name(text, &mut i) };
    let Some(operand) = operand else { return (links, i) };
    links.push(link(GoChainLinkKind::Operand, operand));
    loop {
        while matches!(bytes.get(i), Some(b' ' | b'\t')) {
            i += 1;
        }
        let read = match bytes.get(i) {
            Some(b'.') => {
                i += 1;
                i += leading_whitespace(text.get(i..).unwrap_or(""));
                if bytes.get(i) == Some(&b'(') {
                    group(text, &mut i).map(|t| link(GoChainLinkKind::Assert, t.trim()))
                } else {
                    name(text, &mut i).map(|m| link(GoChainLinkKind::Select, m))
                }
            }
            Some(&c @ (b'(' | b'[')) => {
                let kind = if c == b'(' { GoChainLinkKind::Call } else { GoChainLinkKind::Index };
                let inner = group(text, &mut i);
                if inner.is_none() {
                    links.push(link(kind, ""));
                }
                inner.map(|t| link(kind, t))
            }
            Some(b'{') if composite && bytes.get(start) != Some(&b'(') && takes_composite(&links) => {
                group(text, &mut i).map(|t| link(GoChainLinkKind::Composite, t))
            }
            _ => None,
        };
        match read {
            Some(next) => links.push(next),
            None => break,
        }
    }
    (links, i)
}

fn link(kind: GoChainLinkKind, text: &str) -> GoChainLink {
    GoChainLink { kind, text: text.to_string() }
}

/// A type so far: at most three links, each an operand, a selector or an index.
fn takes_composite(links: &[GoChainLink]) -> bool {
    use GoChainLinkKind::{Index, Operand, Select};
    links.len() <= 3 && links.iter().all(|l| matches!(l.kind, Operand | Select | Index))
}

/// The byte length of the whitespace (`\s`, line breaks included) `text` starts with.
fn leading_whitespace(text: &str) -> usize {
    text.chars().take_while(|c| c.is_whitespace()).map(char::len_utf8).sum()
}

/// The name `[A-Za-z_]\w*` at `*i`, moving `*i` past it.
fn name<'t>(text: &'t str, i: &mut usize) -> Option<&'t str> {
    let bytes = text.as_bytes();
    let first = *bytes.get(*i)?;
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return None;
    }
    let start = *i;
    let mut end = start + 1;
    while bytes.get(end).is_some_and(|&c| is_go_ident_byte(c)) {
        end += 1;
    }
    *i = end;
    text.get(start..end)
}

/// What the brackets at `*i` hold, moving `*i` past them; `None`, with `*i` unmoved, when they do not close.
fn group<'t>(text: &'t str, i: &mut usize) -> Option<&'t str> {
    let close = go_closing_bracket(text, *i)?;
    let inner = text.get(*i + 1..close)?;
    *i = close + 1;
    Some(inner)
}
