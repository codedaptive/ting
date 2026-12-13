//! The href one argument expression names (fork frameworks/expo-router.ts:336-400).

use crate::index_at_depth0::index_at_depth0;
use crate::match_paren::match_paren;
use crate::read_string_at::read_string_at;
use crate::strip_cast_tail::strip_cast_tail;
use crate::to_href::to_href;
use crate::href_literal::HrefLiteral;
use regex::Regex;
use std::sync::LazyLock;

/// expo-router.ts:396: the `pathname:` key of an `Href` object.
static PATHNAME: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r"\bpathname\s*:\s*"));

/// expo-router.ts:353: nested ternaries followed, at most.
const MAX_TERNARY_STEPS: usize = 64;

/// The href of a string, a template, an object with a literal `pathname`, or a conditional whose arms are those,
/// after removing a trailing cast and grouping parens. A conditional's arms are flattened in source order: the first
/// is the href, the rest its alternates; an arm that is not static drops out (:377-393). Anything else is `None`.
pub fn parse_href_expression(expr: &str) -> Option<HrefLiteral> {
    let mut args = strip_cast_tail(expr.trim());
    while args.starts_with('(') && match_paren(args, 0) == Some(args.len() - 1) {
        args = strip_cast_tail(args[1..args.len() - 1].trim());
    }
    if args.is_empty() {
        return None;
    }
    if let Some(q) = index_at_depth0(args, b'?', 0).filter(|&q| q > 0) {
        if let Some(colon) = ternary_colon(args, q).filter(|&colon| colon > q) {
            return conditional(&args[q + 1..colon], &args[colon + 1..]);
        }
    }
    if args.starts_with('{') {
        let key = PATHNAME.as_ref().ok()?.find(args)?;
        return to_href(read_string_at(args, key.end()).as_deref());
    }
    to_href(read_string_at(args, 0).as_deref())
}

/// The two arms of a conditional as one href: every static arm, flattened, the first leading.
fn conditional(yes: &str, no: &str) -> Option<HrefLiteral> {
    let mut arms: Vec<HrefLiteral> = [parse_href_expression(yes), parse_href_expression(no)]
        .into_iter()
        .flatten()
        .flat_map(|arm| {
            let alternates = arm.alternates;
            let head = HrefLiteral { path: arm.path, display: arm.display, alternates: Vec::new() };
            std::iter::once(head).chain(alternates)
        })
        .collect();
    if arms.is_empty() {
        return None;
    }
    let head = arms.remove(0);
    Some(HrefLiteral { alternates: arms, ..head })
}

/// The `:` closing the ternary whose `?` is at `q`, pairing nested ternaries (expo-router.ts:350-367).
fn ternary_colon(s: &str, q: usize) -> Option<usize> {
    let mut depth = 0;
    let mut i = q + 1;
    for _ in 0..MAX_TERNARY_STEPS {
        let next_colon = index_at_depth0(s, b':', i)?;
        match index_at_depth0(s, b'?', i) {
            Some(next_q) if next_q < next_colon => {
                depth += 1;
                i = next_q + 1;
            }
            _ if depth == 0 => return Some(next_colon),
            _ => {
                depth -= 1;
                i = next_colon + 1;
            }
        }
    }
    None
}
