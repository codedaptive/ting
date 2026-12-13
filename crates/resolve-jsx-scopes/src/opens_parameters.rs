//! `opens_parameters`: whether a `(` opens a parameter list (4fdda779 callback-synthesizer.ts:2367-2369,
//! 2493-2504).

use std::sync::LazyLock;

use regex::Regex;

use resolve_jsx_syntax::byte_at;
use resolve_jsx_syntax::is_id_char;
use crate::matching_closer::matching_closer;
use resolve_jsx_syntax::skip_space;
use crate::word_ending_at::word_ending_at;

/// After a parameter list: a return type on its line, then `=>` or a body (the fork's sticky `PARAMETERS_END`,
/// anchored here).
static PARAMETERS_END: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^\s*(?::[^=;{}()\n]*)?(?:=>|\{)"));

/// Heads whose parentheses hold a condition, never parameters.
const CONTROL_HEADS: [&str; 5] = ["if", "while", "for", "switch", "with"];

/// Whether the `(` at `paren` opens a parameter list: an arrow or a body follows its `)`, and no control-flow
/// keyword precedes it (`if ([a, B].includes(x)) {`).
pub(crate) fn opens_parameters(code: &str, paren: isize) -> bool {
    let p = skip_space(code, paren - 1, -1);
    if is_id_char(byte_at(code, p)) && CONTROL_HEADS.contains(&word_ending_at(code, p)) {
        return false;
    }
    let close = matching_closer(code, paren);
    let rest = usize::try_from(close + 1)
        .ok()
        .filter(|_| close >= 0)
        .and_then(|after| code.get(after..));
    rest.is_some_and(|rest| PARAMETERS_END.as_ref().is_ok_and(|re| re.is_match(rest)))
}
