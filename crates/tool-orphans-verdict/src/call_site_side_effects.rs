//! `call_site_side_effects`: whether one call site passes an argument with side effects (server spec rule 64,
//! reason 5).

use ::extract_arg_side_effects::ArgSideEffectsAnswer;

/// True when any argument `arg_side_effects` read has side effects, and when the arguments could not be read (no
/// call at the place, or a language it cannot read): rule 64 counts such a call site as passing one.
pub fn call_site_side_effects(answer: &ArgSideEffectsAnswer) -> bool {
    match answer {
        ArgSideEffectsAnswer::Args(flags) => flags.contains(&true),
        ArgSideEffectsAnswer::NoCall | ArgSideEffectsAnswer::Unsupported => true,
    }
}
