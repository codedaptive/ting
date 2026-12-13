//! `go_value_is_call`: whether the value a Go declaration gives its name is a call.

use std::sync::LazyLock;

use regex::Regex;

use crate::go_header_value_end::go_header_value_end;
use crate::go_split_top_level::go_split_top_level;
use resolve_go_scope::go_statement_end;
use resolve_go_declarations::{GoDecl, GoDeclKind, go_window};

/// A `range` clause (fork line 26999).
static RANGE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*range(?:[^A-Za-z0-9_]|$)").ok());
/// A type assertion or a type switch's guard at the value's end, `.(T)` or `.(type)` (fork line 27004).
static ASSERTION: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\.\s*\([^()]*(?:\([^()]*\)[^()]*)*\)\s*$").ok());
/// A name or `(` that ends in `)`: a call or a conversion (fork line 27005).
static CALL: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?s)^\s*[A-Za-z_(].*\)\s*$").ok());
/// The builtins `new`, `make` and `append` (fork line 27005).
static BUILTIN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*(?:new|make|append)\s*\(").ok());

/// Whether the value `decl` gives its name in the blanked `code` is a call or a conversion: `f(…)`, `pkg.F(…)`,
/// `x.M(…)`, `T(x)`, `a.b().C(…)`, alone or as this name's place among several values (`a, b := f(), g()`) (fork
/// `goValueIsCall`, `src/resolution/name-matcher.ts:26988-27006`). Not a `range` clause, a builtin's
/// `make`/`new`/`append`, an assertion or a type switch's guard. A header's value ends at its `;` or block, any other
/// at its statement's end. A declaration with no value is no call.
pub fn go_value_is_call(decl: &GoDecl, code: &str) -> bool {
    let Some(value) = decl.value else { return false };
    let end = match decl.kind {
        GoDeclKind::Header => go_header_value_end(code, value.at),
        _ => go_statement_end(code, value.at),
    };
    let rhs = go_window(code, value.at, end);
    if is_match(&RANGE, rhs) {
        return false;
    }
    let values = go_split_top_level(rhs, ",");
    let text = values.get(value.k).filter(|_| values.len() == value.n).copied().unwrap_or(rhs);
    !is_match(&ASSERTION, text) && is_match(&CALL, text) && !is_match(&BUILTIN, text)
}

fn is_match(pattern: &Option<Regex>, text: &str) -> bool {
    pattern.as_ref().is_some_and(|re| re.is_match(text))
}
