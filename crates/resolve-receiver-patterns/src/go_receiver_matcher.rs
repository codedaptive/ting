//! `go_receiver_matcher`: reads a Go receiver's type off a line that declares it.

use resolve_base_cache::cached_regex::cached_regex;

/// The raw types a Go line declares `receiver` with, one per fork Go pattern that matches
/// (`buildLocalReceiverTypePatterns`, name-matcher.ts:22849-22866), in the fork's order: `receiver := Type{` or
/// `&Type{` (a composite literal), `var receiver Type` or `*Type`, a receiver or parameter of a lowercase type where a
/// parameter list puts it (`func (s *server)`, `f(h *handler)`, after `(`, `,` or the line's start and before `,`,
/// `)` or the line's end, type arguments allowed), and `receiver Type` with a capitalized type (a typed parameter or
/// method receiver). JavaScript's `\w` is ASCII, so the classes are spelled out. `None` when the receiver cannot form
/// a pattern. Each capture is the written type (`chi.Mux`), not yet normalized.
pub fn go_receiver_matcher(receiver: &str) -> Option<impl Fn(&str) -> Vec<String>> {
    let r = regex::escape(receiver);
    let b = r"(?-u:\b)";
    let patterns = [
        format!(r"{b}{r}{b}\s*:=\s*&?([A-Za-z_][A-Za-z0-9_.]*)\s*\{{"),
        format!(r"{b}var\s+{r}\s+\*?([A-Za-z_][A-Za-z0-9_.]*)"),
        format!(r"(?:^|[(,])\s*{r}\s+\*?([a-z_][A-Za-z0-9_]*)\s*(?:\[[^\]]*\])?\s*(?:[,)]|$)"),
        format!(r"{b}{r}\s+\*?([A-Z][A-Za-z0-9_.]*)"),
    ]
    .iter()
    .map(|p| cached_regex(p))
    .collect::<Option<Vec<_>>>()?;
    Some(move |line: &str| {
        patterns
            .iter()
            .filter_map(|p| p.captures(line).map(|c| c[1].to_string()))
            .collect()
    })
}
