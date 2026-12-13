//! `ts_field_on_line`: the first declaration of a field one TS/JS class-body line holds.

use crate::is_ts_token_char::is_ts_token_char;
use crate::ts_field_line::TsFieldLine;
use crate::ts_injects_instance::TsInjector;
use regex::{Captures, Regex};
use std::sync::LazyLock;

/// Which declaration a pattern matches, and so where its captures sit (fork `TsFieldPattern`, `name-matcher.ts:30261`).
#[derive(Clone, Copy)]
enum Shape {
    /// The type in group 1; a value's type when true.
    Plain(bool),
    /// Holder 1, method 2, an inner `createInstance` 3, the type 4.
    Wrapped,
    /// The injector 1, its type argument 2, its argument 3.
    Injected,
}

// Fork `TS_FIELD_PATTERNS_AT`, `name-matcher.ts:30136-30142`, in order: the field spelled `[\w$#]+` and tried
// anchored at a whole-token occurrence of it, where it consumes exactly the field (every pattern needs `\s`, `?`,
// `!`, `:` or `=` next). JavaScript's ASCII `\w` is written out and its `\b` is `(?-u:\b)` (Rust's are Unicode); the
// regex crate has no lookbehind or sticky flag, so `ts_field_on_line` finds the positions itself and each pattern
// is anchored with `^` on the rest of the line. A compile error reads no declaration.
static PATTERNS: LazyLock<Result<Vec<(Regex, Shape)>, regex::Error>> = LazyLock::new(|| {
    const FIELD: &str = r"^[0-9A-Za-z_$#]+(?-u:\b)";
    [
        (r"\s*[?!]?\s*:\s*(?:readonly\s+)?typeof\s+([A-Za-z_$][0-9A-Za-z_.$]*)", Shape::Plain(true)),
        (r"\s*[?!]?\s*:\s*(?:readonly\s+)?([A-Za-z_$][0-9A-Za-z_.$]*)", Shape::Plain(false)),
        (r"\s*=\s*new\s+([A-Za-z_$][0-9A-Za-z_.$]*)", Shape::Plain(false)),
        (
            r"\s*=\s*this\.(?:([0-9A-Za-z_$#]+)\.)?([0-9A-Za-z_$#]+)\(\s*(?:new\s+|((?:this\.)?(?:[0-9A-Za-z_$#]+\.)*createInstance)\s*\(\s*)([A-Za-z_$][0-9A-Za-z_.$]*)",
            Shape::Wrapped,
        ),
        (
            r"\s*=\s*(inject|(?:this\.)?(?:[0-9A-Za-z_$#]+\.)*createInstance)\s*(?:<\s*([A-Z][0-9A-Za-z_.$]*)[^;=(){}]*>)?\s*\(\s*([A-Z][0-9A-Za-z_.$]*)",
            Shape::Injected,
        ),
    ]
    .into_iter()
    .map(|(rest, shape)| Regex::new(&format!("{FIELD}{rest}")).map(|re| (re, shape)))
    .collect()
});

// Fork `TS_ARRAY_SUFFIX`, `name-matcher.ts:30089`: `[]` after the type, past any type arguments. A compile error
// reads no array.
static ARRAY_SUFFIX: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^\s*(?:<[^;=(){}<>]*(?:<[^;=(){}<>]*>[^;=(){}<>]*)*>)?\s*\[\s*\]"));

/// The byte offsets where `field` stands on `line` as a whole token: no token character right before or right after
/// it (fork `name-matcher.ts:30223-30227`).
fn token_positions(line: &str, field: &str) -> Vec<usize> {
    line.char_indices()
        .map(|(i, _)| i)
        .filter(|&i| line[i..].starts_with(field))
        .filter(|&i| !line[..i].chars().next_back().is_some_and(is_ts_token_char))
        .filter(|&i| !line[i + field.len()..].chars().next().is_some_and(is_ts_token_char))
        .collect()
}

/// The declaration `found`, matched at byte `at` of `line` by a pattern of `shape`, holds (fork `tsFieldMatch`
/// :30145-30165; the element type it also reads is not ported). None when the pattern captured no type.
fn field_match(shape: Shape, found: &Captures, line: &str, at: usize) -> Option<TsFieldLine> {
    let whole = found.get(0)?;
    let group = |i: usize| found.get(i).map(|m| m.as_str().to_owned());
    let type_name = match shape {
        Shape::Plain(_) => group(1),
        Shape::Wrapped => group(4),
        Shape::Injected => group(2).or_else(|| group(3)),
    }?;
    // Fork :30157-30159: a wrapped call's inner injector is a `createInstance`; a bare one is `inject` only when
    // written so.
    let (via, injector) = match shape {
        Shape::Plain(_) => (None, None),
        Shape::Wrapped => (Some((group(1), group(2)?)), found.get(3).map(|_| TsInjector::CreateInstance)),
        Shape::Injected if group(1).as_deref() == Some("inject") => (None, Some(TsInjector::Inject)),
        Shape::Injected => (None, Some(TsInjector::CreateInstance)),
    };
    Some(TsFieldLine {
        type_name,
        value_type: matches!(shape, Shape::Plain(true)),
        array: ARRAY_SUFFIX.as_ref().is_ok_and(|re| re.is_match(&line[at + whole.end()..])),
        open: match shape {
            Shape::Plain(_) => 0,
            _ => at + whole.as_str().find('(').unwrap_or(0),
        },
        via,
        injector,
    })
}

/// The first declaration of `field` on `line`, each pattern in order tried at every whole-token position of the
/// field before the next pattern (fork `tsFieldOnLine`, `name-matcher.ts:30221-30238`): a typed field `next: Service`
/// (also `?:`, `!:`, `readonly`), a `typeof` value type, a construction `child = new Service()`, a wrapper
/// `this._register(new X())` or an injector `inject(X)`. None when no pattern matches.
pub(crate) fn ts_field_on_line(line: &str, field: &str) -> Option<TsFieldLine> {
    let at = token_positions(line, field);
    PATTERNS.as_ref().ok()?.iter().find_map(|(re, shape)| {
        at.iter().find_map(|&i| field_match(*shape, &re.captures(&line[i..])?, line, i))
    })
}
