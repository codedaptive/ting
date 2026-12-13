//! Join the literal path segments of a Vapor route or group.

use regex::Regex;
use std::sync::LazyLock;

/// An argument that is one string literal and nothing else but whitespace.
static UNLABELED_LITERAL: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"^\s*"[^"]*"\s*$"#));

/// A string literal; group 1 is its text.
static LITERAL: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#""([^"]*)""#));

pub(crate) fn vapor_route_arguments(prefix: &str, args: &str, unlabeled_only: bool) -> String {
    let text = if unlabeled_only {
        args.split(',')
            .filter(|arg| {
                UNLABELED_LITERAL
                    .as_ref()
                    .is_ok_and(|pattern| pattern.is_match(arg))
            })
            .collect::<Vec<_>>()
            .join(",")
    } else {
        args.to_string()
    };
    let mut path = prefix.to_string();
    if let Ok(pattern) = LITERAL.as_ref() {
        for segment in pattern.captures_iter(&text) {
            path.push('/');
            path.push_str(&segment[1]);
        }
    }
    path
}
