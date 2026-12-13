//! A literal as an href (fork frameworks/expo-router.ts:328-334).

use crate::hole::HOLE;
use crate::href_literal::HrefLiteral;

/// The href a literal names: its path is the text before the first `?` or `#`; its display is the whole literal with
/// each [`HOLE`] shown as `${…}`. `None` for no literal, an empty one, or one with an empty path (`?x=1`).
pub fn to_href(literal: Option<&str>) -> Option<HrefLiteral> {
    let literal = literal.filter(|l| !l.is_empty())?;
    let path = &literal[..literal.find(['?', '#']).unwrap_or(literal.len())];
    if path.is_empty() {
        return None;
    }
    Some(HrefLiteral {
        path: path.to_string(),
        display: literal.replace(HOLE, "${…}"),
        alternates: Vec::new(),
    })
}
