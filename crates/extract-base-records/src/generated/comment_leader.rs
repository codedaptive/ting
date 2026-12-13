//! `COMMENT_LEADER`: the line-comment leaders a header marker must sit behind.

use std::sync::LazyLock;

use regex::Regex;

/// Line-comment leaders across the indexed languages: `--` SQL/Lua, `%` Erlang/LaTeX, `;` Lisp/ini, `'` VB, `!`
/// Fortran, `*` a continuation line inside a block comment, after any whitespace (a BOM included, as JavaScript's
/// `\s` includes it). A marker counts only on such a line or inside an open block, which rules out string literals
/// and identifiers that merely hold the words. A fixed literal; were it not to compile it would match nothing.
pub(super) static COMMENT_LEADER: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)^[\s\x{FEFF}]*(?://|/\*+|\*+/?|#+|--+|<!--|%+|;+|'|!|\(\*|\{-|"{3}|'{3}|=begin|<#|@rem(?-u:\b)|rem(?-u:\b))"#,
    )
    .ok()
});
