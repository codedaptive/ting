//! `line_anchor_pass`: the third pass of the fork's `extractQueryPaths`: prose line ranges.

use std::sync::OnceLock;

use regex::Regex;

use super::pin_state::PinState;
use super::strip_wrapping::line_span;
use crate::QueryLineAnchor;

/// Bind prose line ranges (`lines 900-1003`, `line 42`, `L88-L120`, `lines 900 to 1003`) to the nearest token that
/// pinned one file, and take them out of the query. A bare number counts only after a `line`/`lines` word or right
/// after such a path token; the `L` form counts on its own. Nothing happens when no token pinned exactly one file.
pub(super) fn line_anchor_pass(state: &mut PinState) {
    static LINE_NUMBER: OnceLock<Regex> = OnceLock::new();
    let line_number = LINE_NUMBER.get_or_init(|| {
        Regex::new(r"^(L?)([0-9]+)(?:(?:-|–|\.\.)L?([0-9]+))?$").expect("valid regex")
    });
    if state.single_file_at.is_empty() {
        return;
    }
    let tokens = state.tokens.clone();
    for i in 0..tokens.len() {
        if state.consumed.contains(&i) {
            continue;
        }
        let after_word = i > 0
            && !state.consumed.contains(&(i - 1))
            && is_line_word(strip_punctuation(tokens[i - 1]));
        let after_path = i > 0 && state.single_file_at.iter().any(|(at, _)| *at == i - 1);
        let Some(m) = line_number.captures(strip_punctuation(tokens[i])) else {
            continue;
        };
        if m[1].is_empty() && !after_word && !after_path {
            continue;
        }
        let mut span = line_span(&m[2], m.get(3).map(|x| x.as_str()));
        let mut used = vec![i];
        if span.is_some()
            && m.get(3).is_none()
            && i + 2 < tokens.len()
            && is_range_word(strip_punctuation(tokens[i + 1]))
        {
            if let Some(tail) = line_number.captures(strip_punctuation(tokens[i + 2])) {
                if tail.get(3).is_none() {
                    span = line_span(&m[2], Some(&tail[2]));
                    used.extend([i + 1, i + 2]);
                }
            }
        }
        let Some((start, end)) = span else {
            continue;
        };
        let file = nearest_file(&state.single_file_at, i);
        state.anchors.push(QueryLineAnchor { file, start, end });
        state.consumed.extend(used);
        if after_word {
            state.consumed.insert(i - 1);
        }
    }
}

/// The file of the path token nearest to position `i` (on a tie, the one recorded first).
fn nearest_file(single_file_at: &[(usize, String)], i: usize) -> String {
    let mut best = &single_file_at[0];
    for entry in single_file_at {
        if entry.0.abs_diff(i) < best.0.abs_diff(i) {
            best = entry;
        }
    }
    best.1.clone()
}

/// The fork's `/^lines?$/i` (ASCII case-insensitive).
fn is_line_word(token: &str) -> bool {
    token.eq_ignore_ascii_case("line") || token.eq_ignore_ascii_case("lines")
}

/// The fork's `/^(?:to|through|thru)$/i`: the connective in `lines 900 to 1003`.
fn is_range_word(token: &str) -> bool {
    ["to", "through", "thru"]
        .iter()
        .any(|w| token.eq_ignore_ascii_case(w))
}

/// The prose punctuation a line-number token can carry: leading `( ' " ` [`, trailing `) ' " ` ] . , ; : ! ?`.
fn strip_punctuation(token: &str) -> &str {
    token
        .trim_start_matches(['(', '\'', '"', '`', '['])
        .trim_end_matches([')', '\'', '"', '`', ']', '.', ',', ';', ':', '!', '?'])
}
