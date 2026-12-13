//! A TypeScript cast removed from the end of an expression (fork frameworks/expo-router.ts:371,374,465).

use regex::Regex;
use std::sync::LazyLock;

/// expo-router.ts:465 (`CAST_TAIL`), with the fork's ASCII `\w` spelled out.
static CAST_TAIL: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"\s+(?:as|satisfies)\s+[0-9A-Za-z_$.<>\[\]|&\s]+$"));

/// `expr` without a trailing `as T` / `satisfies T`: a cast says nothing about the value.
pub(crate) fn strip_cast_tail(expr: &str) -> &str {
    match CAST_TAIL.as_ref().ok().and_then(|re| re.find(expr)) {
        Some(tail) => &expr[..tail.start()],
        None => expr,
    }
}
