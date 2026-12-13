//! `is_dfm_end`: the fork's block-end pattern (`dfm-extractor.ts` `endPattern`).

use super::space_end;

/// Whether a DFM line (a `js_view`) matches `/^\s*end\s*$/`: `end` alone between whitespace, case-sensitive.
pub(crate) fn is_dfm_end(line: &[u8]) -> bool {
    let at = space_end(line, 0);
    line[at..].starts_with(b"end") && space_end(line, at + 3) == line.len()
}
