//! `compare_parameter_types`: how an override's parameter types compare with its base's (4fdda779,
//! override-parameters.ts:95-101, :107-155).

use std::collections::HashSet;

use crate::fit::Fit;
use ::resolve_base_cache::cached_regex::cached_regex;

/// Past this length a type is not matched against a pattern: each type parameter in it is a `.+`.
const MAX_PATTERN_TYPE_LENGTH: usize = 200;

/// How `have`, an override's parameter types, compare with `want`, the base's, position by position (the lists are as
/// long as each other): `Same` when every type is the base's, `Differs` at the first type told apart, else `Maybe`.
/// A type is possibly the base's when the two agree with type arguments and `?` dropped (`List<string>` and a raw
/// `List`), or when the base's names one of `scope`'s type parameters and the override's fills it in (`T` and
/// `string`). `scope` gives the type parameters the base can name, asked for only when nothing cheaper decides.
pub(crate) fn compare_parameter_types<'a>(
    want: &[String],
    have: &[String],
    scope: &dyn Fn() -> &'a HashSet<String>,
) -> Fit {
    let mut fit = Fit::Same;
    for (a, b) in want.iter().zip(have) {
        if a == b {
            continue;
        }
        if loose_type(a) == loose_type(b) || fits_with_type_parameters(a, scope(), b) {
            fit = Fit::Maybe;
        } else {
            return Fit::Differs;
        }
    }
    fit
}

/// A type without its type arguments and nullable marks: `List<string>?` is `List`.
fn loose_type(ty: &str) -> String {
    let mut out = String::with_capacity(ty.len());
    let mut opens = Vec::new();
    for c in ty.chars() {
        match c {
            '<' => {
                opens.push(out.len());
                out.push(c);
            }
            '>' => match opens.pop() {
                Some(at) => out.truncate(at),
                None => out.push(c),
            },
            '?' => {}
            _ => out.push(c),
        }
    }
    out
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

/// Whether `ty` is `pattern` with each type parameter it names filled in: `List<string>` is `List<T>`, and `string`
/// is `T`. A type too long to match cheaply fits when the pattern names a type parameter at all.
fn fits_with_type_parameters(pattern: &str, type_parameters: &HashSet<String>, ty: &str) -> bool {
    if type_parameters.is_empty() {
        return false;
    }
    let mut source = String::from("^");
    let mut named = false;
    let mut rest = pattern;
    while let Some(c) = rest.chars().next() {
        let len = if c.is_ascii_alphabetic() || c == '_' || c == '$' {
            rest.find(|c: char| !is_word(c)).unwrap_or(rest.len())
        } else {
            c.len_utf8()
        };
        let part = &rest[..len];
        if type_parameters.contains(part) {
            named = true;
            source.push_str(".+");
        } else {
            source.push_str(&regex::escape(part));
        }
        rest = &rest[len..];
    }
    if pattern.len() > MAX_PATTERN_TYPE_LENGTH || ty.len() > MAX_PATTERN_TYPE_LENGTH {
        return named;
    }
    source.push('$');
    named && cached_regex(&source).is_some_and(|re| re.is_match(ty))
}
