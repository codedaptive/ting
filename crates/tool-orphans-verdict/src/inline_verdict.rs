//! `inline_verdict`: which of rule 64's reasons `inline_check` answers (server spec rule 64).

/// The reason given when a call site passes an argument with side effects (rule 64, reason 5).
const SIDE_EFFECT_ARG: &str = "side-effect-arg";

/// The reasons that come before reason 5 in the contract's order (rule 64, reasons 1-4).
const BEFORE_SIDE_EFFECT_ARG: [&str; 4] = ["defer", "spawn", "captures", "multi-return"];

/// The reason `inlinable: false` gives, or None when the function is inlinable.
/// - `reasons`: the contract words of rule 64's reasons 1-4 and 6 that apply, in the contract's order, as extract
///   reports them (`defer`, `spawn`, `captures`, `multi-return`, `not-single-statement`).
/// - `side_effect_arg`: true when any call site passes an argument with side effects (reason 5).
///
/// Answers the first reason that applies in the contract's order, with `side-effect-arg` between `multi-return` and
/// `not-single-statement`.
pub fn inline_verdict(reasons: &[&'static str], side_effect_arg: bool) -> Option<&'static str> {
    let first = reasons.first().copied();
    match first {
        Some(reason) if BEFORE_SIDE_EFFECT_ARG.contains(&reason) => Some(reason),
        _ if side_effect_arg => Some(SIDE_EFFECT_ARG),
        _ => first,
    }
}
