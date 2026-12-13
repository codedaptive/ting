use ::source_model::js::is_js_space;

/// The class of the token before, as the expression lexer needs it: what may follow, and what a `/` means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PrevToken {
    /// The expression's start, an operator or an opening bracket: a `/` starts a regex.
    Start,
    /// A value (identifier, literal, closing bracket): a `/` is division.
    Operand,
    /// A `.` or `?.`: the next word is a member tail, not a path root.
    Dot,
    /// `new`: the call that follows constructs, so it is not a call.
    New,
    /// `function` or `class`: the next word is the declared name.
    Decl,
}

/// A `(` not closed yet in a template expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OpenParen {
    /// Its offset.
    pub(crate) open: usize,
    /// The index, among the calls found so far, of the call this paren opens; None when it opens none.
    pub(crate) call: Option<usize>,
    /// It opens a `function`'s parameter list.
    pub(crate) params: bool,
}

/// The offset of the last non-whitespace unit before `i` in `s` (a `js_view`), not before `floor`; None when there
/// is none (the fork's `floor - 1`).
pub(crate) fn previous_non_ws(s: &[u8], i: usize, floor: usize) -> Option<usize> {
    (floor..i).rev().find(|&k| !is_js_space(s[k]))
}

/// The first offset at or after `at` in `s` (a `js_view`) that is not whitespace, or `end`.
pub(crate) fn skip_ws(s: &[u8], mut at: usize, end: usize) -> usize {
    while at < end && is_js_space(s[at]) {
        at += 1;
    }
    at
}
