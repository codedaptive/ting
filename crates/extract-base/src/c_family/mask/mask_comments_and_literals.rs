//! `mask_comments_and_literals`: the fork's `maskCppCommentsAndLiterals`.

use ::source_model::js::blank_units;
use ::source_model::js::js_view;
use super::cpp_lexemes;

/// `units` with its comments and string and character literals turned to spaces, line endings kept, so a scan for
/// code never reads a word in a comment or a literal and every offset still lines up with the source.
pub fn mask_comments_and_literals(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    for (start, end, _) in cpp_lexemes(&js_view(units)) {
        blank_units(&mut out, start, end, b"\r\n");
    }
    out
}
