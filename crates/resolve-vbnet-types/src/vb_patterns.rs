//! `VbPatterns`: one name's compiled patterns that find its binding on a VB.NET line.

use regex::Regex;

/// One name's patterns, matched without regard to case (fork `VbPatterns`, vbnet-receivers.ts:196-211).
pub(crate) struct VbPatterns {
    /// The name itself; `declared` is checked around each occurrence.
    pub(crate) name: Regex,
    /// `name As T`, `name() As T`, `name As New T`; group 1 the array bounds, group 2 the `New`. The fork's
    /// `(?<![\w.])` before the name is checked by hand.
    pub(crate) as_clause: Regex,
    /// `Dim name, other As T`: a declarator sharing the next one's type.
    pub(crate) listed: Regex,
    /// A keyword or `,`/`(` then `name` and its type character (group 1). The fork's array bounds and its
    /// `(?![\w$%&!#@])` after them are checked by hand.
    pub(crate) type_char: Regex,
    /// `Dim name =`; the fork's `(?!=)` after it is checked by hand.
    pub(crate) inferred: Regex,
    /// `For Each name In collection` (group 1).
    pub(crate) for_each: Regex,
    /// A binding that names no type: `For name = …`, `Function(name)`, `From name In`, `Catch name`.
    pub(crate) loose: Regex,
}
