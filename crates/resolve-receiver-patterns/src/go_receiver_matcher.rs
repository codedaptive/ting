//! `go_receiver_matcher`: reads a Go receiver's type off a line that declares it.

use ::resolve_base::cached_regex::cached_regex;
use resolve_go_memo::GoTypeRef;
use resolve_go_types::GoTypeText;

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

/// The fork's `GoReceiverDecl` (name-matcher.ts:26112-26132). Each field's outer `None` is the fork's unset
/// (`undefined`); an inner `None` is its `null`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GoReceiverDecl {
    /// The type as the declaration spells it (`pkg.Type`, `*server`): its qualifier says which package declares it.
    pub raw: Option<String>,
    /// The file `raw` is written in when it is not the call's: a callee's signature spells a result's type.
    pub file: Option<String>,
    /// The type of the call's or conversion's value a local's declaration gives it; `Some(None)` for one with no
    /// project method.
    pub valued: Option<Option<GoTypeText>>,
    /// For a local bound from a type assertion, the project type Go finds for it; `Some(None)` for one with no
    /// method the project declares.
    pub asserted: Option<Option<GoTypeRef>>,
    /// The named type a parameter or local's declaration in scope writes (`clock.PassiveClock`, `Store`);
    /// `Some(None)` for a type literal.
    pub declared: Option<Option<String>>,
    /// The 1-based line the declaration patterns read the type on.
    pub line: Option<usize>,
}
