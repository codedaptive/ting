//! `cpp_parameter_type`: the type a C++ parameter declaration writes.

use regex::Regex;
use std::sync::LazyLock;

/// A type, then the parameter's name and an optional array bound (fork `cppParameterType`'s pattern).
static NAMED: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^(.*[A-Za-z0-9_>*&\s])(?-u:\b)[A-Za-z_][A-Za-z0-9_]*\s*(?:\[[^\]]*\])?$").ok()
});
/// A word that is no type on its own, so the name after it is part of the type: `unsigned int`.
static LONE_QUALIFIER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:const|volatile|unsigned|signed|struct|class|enum)\s*$").ok());

/// The parameter's text before its top-level `=` (outside `<>`, `()` and `[]`), trimmed.
fn without_default(param: &str) -> &str {
    let mut depth = 0isize;
    for (i, c) in param.char_indices() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            '=' if depth == 0 => return param[..i].trim(),
            _ => {}
        }
    }
    param.trim()
}

/// The C++ parameter declaration `param`'s type, without its default argument and its name: `int` for `int argc`,
/// `const char *const` for `const char *const argv[]`, `bool` for `bool required = false`. The text as it is when no
/// type with a letter comes before a name, or only a qualifier does (`unsigned int`) (fork `cppParameterType`,
/// name-matcher.ts:19689-19704).
pub(crate) fn cpp_parameter_type(param: &str) -> String {
    let text = without_default(param);
    let typed = NAMED.as_ref().and_then(|named| named.captures(text)).map(|c| c[1].trim().to_owned());
    match typed {
        Some(ty)
            if ty.chars().any(|c| c.is_ascii_alphabetic() || c == '_')
                && !LONE_QUALIFIER.as_ref().is_some_and(|q| q.is_match(&ty)) =>
        {
            ty
        }
        _ => text.to_owned(),
    }
}
