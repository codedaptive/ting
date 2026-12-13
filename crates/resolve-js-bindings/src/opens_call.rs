//! `opens_call`: whether text opens a call's arguments.

/// Fork `CALL_OPENER` (`name-matcher.ts:4567`), sticky at the start of `rest`: `\s*(?:\?\.\s*)?[(<]`, an optional
/// call's `?.(` and a generic call's `<` included.
pub fn opens_call(rest: &str) -> bool {
    let rest = rest.trim_start();
    rest.strip_prefix("?.").map_or(rest, str::trim_start).starts_with(['(', '<'])
}
