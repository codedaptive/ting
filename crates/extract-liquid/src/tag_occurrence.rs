//! `TagOccurrence`: one tag `find_tag_occurrences` found, in either spelling.

/// A Liquid tag the fork's `findTagOccurrences` returns: where its match starts (`index`) and how long it is
/// (`fullMatch.length`), in UTF-16 units; the `[start, end)` of each capture group (tag name first), None for a group
/// that took no part; and the end of the text the match was made in (the braced tag, or the line of a `{% liquid %}`
/// body), where a pattern's `$` would match.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TagOccurrence {
    pub(crate) index: usize,
    pub(crate) len: usize,
    pub(crate) groups: Vec<Option<(usize, usize)>>,
    pub(crate) text_end: usize,
}
