//! `path_pass`: the first pass of the fork's `extractQueryPaths`: slashed paths and dotted basenames.

use std::sync::OnceLock;

use regex::Regex;

use super::normalize_span::normalize_span;
use super::pin_state::PinState;
use super::resolve_span::resolve_span;
use super::strip_wrapping::strip_wrapping;
use search_text::js_length;

/// Spans examined per query: a prose sentence is not 50 paths.
const MAX_CANDIDATE_SPANS: usize = 8;
/// Unresolved spans reported at most.
const MAX_UNRESOLVED: usize = 4;

/// Resolve each token that has a slash or is a dotted basename (`name.ext`), at most 8 of them, while pins last.
/// One that resolves is pinned. One that does not, or resolves to too many files, is taken out of the query and
/// reported when it is ambiguous, clearly path-shaped (2+ segments and an extension), or a dotless slashed span
/// the caller's `exists_on_disk` confirms; anything else (`and/or`, `call/2`, `foo.Bar`) stays in the query.
pub(super) fn path_pass(state: &mut PinState) {
    let collect_limit = if state.symbol_files.is_some() {
        usize::MAX
    } else {
        state.max_matches_per_span
    };
    let mut examined = 0;
    for i in 0..state.tokens.len() {
        if state.pinned.len() >= state.max_pins || examined >= MAX_CANDIDATE_SPANS {
            break;
        }
        let (stripped, lines) = strip_wrapping(state.tokens[i]);
        if js_length(stripped) < 4
            || (!stripped.contains(['/', '\\']) && !is_dotted_basename(stripped))
        {
            continue;
        }
        let normalized = normalize_span(stripped);
        if normalized.is_empty() {
            continue;
        }
        examined += 1;
        let (resolved, over_budget) =
            resolve_span(&normalized.to_lowercase(), &state.index, collect_limit);
        let found = !resolved.is_empty();
        let pinnable = if found {
            state.pinnable_matches(&normalized, resolved)
        } else {
            None
        };
        match pinnable {
            Some(matches) => state.pin(i, &matches, lines),
            None => {
                let ambiguous = over_budget || found;
                if ambiguous
                    || is_clearly_path_shaped(&normalized)
                    || (normalized.contains('/')
                        && state
                            .exists_on_disk
                            .is_some_and(|exists| exists(&normalized)))
                {
                    state.consumed.insert(i);
                    if state.unresolved.len() < MAX_UNRESOLVED {
                        state.unresolved.push(normalized);
                    }
                }
            }
        }
    }
}

/// The fork's `DOTTED_BASENAME`, `/^[^\s/\\]+\.[A-Za-z][A-Za-z0-9]{0,7}$/`. Tokens hold no whitespace (they are
/// split on it), so `[^/\\]` is the same class here.
fn is_dotted_basename(s: &str) -> bool {
    static DOTTED: OnceLock<Regex> = OnceLock::new();
    DOTTED
        .get_or_init(|| Regex::new(r"^[^/\\]+\.[A-Za-z][A-Za-z0-9]{0,7}$").expect("valid regex"))
        .is_match(s)
}

/// Path-shaped beyond doubt: 2+ segments and a dotted basename as the last.
fn is_clearly_path_shaped(normalized: &str) -> bool {
    match normalized.rfind('/') {
        Some(slash) if slash > 0 => is_dotted_basename(&normalized[slash + 1..]),
        _ => false,
    }
}
