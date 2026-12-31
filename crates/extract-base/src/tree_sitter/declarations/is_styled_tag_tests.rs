// codechi:test zut
//! `is_styled_tag`: the pinned `/^styled\b/` test (f2b04c92 tree-sitter.ts:2485, 2536, 2661). A JavaScript `\b`
//! without the `u` flag is the boundary between `[A-Za-z0-9_]` and anything else.

use super::is_styled_tag;

// tree-sitter.ts:2485: `styled` alone, a member tag and a call tag all start with the word `styled`.
#[test]
fn styled_followed_by_a_boundary_is_a_tag() {
    assert!(["styled", "styled.button", "styled(Base)", "styled.div.attrs({})"].iter().all(|t| is_styled_tag(t)));
}

// tree-sitter.ts:2485: a longer identifier starting with `styled` is not the tag.
#[test]
fn styled_continued_by_a_word_character_is_not_a_tag() {
    assert!(["styledFoo", "styled_x", "styled1"].iter().all(|t| !is_styled_tag(t)));
}

// tree-sitter.ts:2485: the regex is anchored at the start.
#[test]
fn styled_not_at_the_start_is_not_a_tag() {
    assert!(["unstyled", "my.styled", " styled"].iter().all(|t| !is_styled_tag(t)));
}

// tree-sitter.ts:2485: `\b` is ASCII-only without the `u` flag, so a non-ASCII letter after `styled` is a boundary.
#[test]
fn a_non_ascii_letter_after_styled_is_a_boundary() {
    assert!(is_styled_tag("styledé"));
}
