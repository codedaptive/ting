//! `ExprScan`: the state of the fork's `scanExpression` (`src/extraction/vue-template-calls.ts`) over one
//! template expression.

use std::collections::HashSet;

use super::{OpenParen, PrevToken, VueTemplateCall};

/// The lexer state over the expression `s[start..end]` (a `js_view`). Its methods each read one token
/// (`expr_scan_word`, `expr_scan_punct`); `scan_expression` drives them.
pub(crate) struct ExprScan<'a> {
    /// The masked component file.
    pub(crate) s: &'a [u8],
    /// Where the expression starts: the floor of `previous_non_ws`.
    pub(crate) start: usize,
    /// Where the expression ends.
    pub(crate) end: usize,
    /// The template scope in force: `v-for` aliases and slot props.
    pub(crate) outer: &'a dyn Fn(&str) -> bool,
    /// Arrow and function parameters bound so far in the expression.
    pub(crate) params: HashSet<String>,
    /// The calls found, each with whether it turned out to be an object literal's method (`{ fmt(v) {…} }`).
    pub(crate) found: Vec<(VueTemplateCall, bool)>,
    /// The `(`s not closed yet.
    pub(crate) parens: Vec<OpenParen>,
    /// The last `(…)` group closed, as its `(` and `)` offsets: an arrow's parameter list when `=>` follows.
    pub(crate) last_group: Option<(usize, usize)>,
    /// The last plain identifier read, when nothing has come after it but spaces, numbers, strings or comments:
    /// an arrow's single parameter when `=>` follows.
    pub(crate) last_ident: Option<String>,
    /// A `function` keyword was read and its parameter list has not opened yet.
    pub(crate) function_pending: bool,
    /// The class of the token before.
    pub(crate) prev: PrevToken,
}
