//! `kebab_pass`: the second pass of the fork's `extractQueryPaths`: extension-less kebab basenames.

use std::sync::OnceLock;

use regex::Regex;

use super::basename_stems::basename_stems;
use super::pin_state::PinState;
use super::strip_wrapping::strip_wrapping;
use search_text::js_length;

/// Pin each remaining token shaped like `background-image-table` whose whole lowercased form is the stem of an
/// indexed basename, while pins last (after the first pass, so explicit paths win the budget). Unlike the first
/// pass, a kebab word naming nothing, or a stem shared by more files than the per-span budget, stays in the query
/// unreported: it may be plain wording (`non-blocking`), and one hot name must not pin half a monorepo.
pub(super) fn kebab_pass(state: &mut PinState) {
    static KEBAB: OnceLock<Regex> = OnceLock::new();
    let kebab =
        KEBAB.get_or_init(|| Regex::new(r"^[A-Za-z0-9]+(?:-[A-Za-z0-9]+)+$").expect("valid regex"));
    let mut stems = None;
    for i in 0..state.tokens.len() {
        if state.pinned.len() >= state.max_pins {
            break;
        }
        if state.consumed.contains(&i) {
            continue;
        }
        let (stripped, lines) = strip_wrapping(state.tokens[i]);
        if js_length(stripped) < 4 || !kebab.is_match(stripped) {
            continue;
        }
        let stems = stems.get_or_insert_with(|| basename_stems(state.indexed_paths));
        let Some(stem_matches) = stems.get(&stripped.to_lowercase()).cloned() else {
            continue;
        };
        if let Some(matches) = state.pinnable_matches(stripped, stem_matches) {
            state.pin(i, &matches, lines);
        }
    }
}
