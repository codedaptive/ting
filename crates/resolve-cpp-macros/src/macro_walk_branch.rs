//! `MacroWalk::branch`.

use crate::macro_truth::MacroTruth;
use crate::macro_walk::MacroWalk;
use shared_text::is_js_whitespace as is_js_space;

impl MacroWalk<'_> {
    /// The truth after the conditional `op` with `expression` (fork cpp-macro-visibility.ts:342-359). `frames` holds,
    /// per open conditional, the truth around it and whether a branch of it is taken. `#if`, `#ifdef` and `#ifndef`
    /// open one, an undecided include guard (`guard`) taken as true; `#endif` closes it, back to the truth around it,
    /// or to `inherited` when none is open or the truth around it is unknown; `#elif` and `#else` are active where no
    /// earlier branch is taken. An `#elif` or `#else` with nothing open changes nothing.
    pub(crate) fn branch(
        &self,
        op: &str,
        expression: &str,
        guard: bool,
        active: Option<bool>,
        inherited: Option<bool>,
        frames: &mut Vec<(Option<bool>, Option<bool>)>,
    ) -> Option<bool> {
        match op {
            "if" | "ifdef" | "ifndef" => {
                let known = self
                    .definitions
                    .get(expression.trim_matches(is_js_space))
                    .and_then(|d| d.defined);
                let selected = match op {
                    "if" => self.condition(expression),
                    "ifndef" => MacroTruth::not(known),
                    _ => known,
                };
                let selected = if selected.is_none() && guard { Some(true) } else { selected };
                frames.push((active, selected));
                MacroTruth::and(active, selected)
            }
            "endif" => frames.pop().and_then(|(parent, _)| parent).or(inherited),
            _ => {
                let Some((parent, taken)) = frames.last_mut() else {
                    return active;
                };
                let test = if op == "else" { Some(true) } else { self.condition(expression) };
                let now = MacroTruth::and(*parent, MacroTruth::and(MacroTruth::not(*taken), test));
                *taken = MacroTruth::or(*taken, test);
                now
            }
        }
    }
}
