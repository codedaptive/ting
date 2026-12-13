//! `MacroWalk::define`.

use crate::macro_directive_event::MacroDirectiveEvent;
use crate::macro_truth::MacroTruth;
use crate::macro_walk::MacroWalk;
use crate::macro_walk_definition::MacroWalkDefinition;

impl MacroWalk<'_> {
    /// Applies a `#define` or `#undef` under `active` at root-file `line`, and records the watched macro's state after
    /// it (fork cpp-macro-visibility.ts:373-395). A name is defined after a `#define` where it was or the define is
    /// active, and after an `#undef` only where it was and the undef is certainly inactive: an `#undef` under an
    /// undecidable condition leaves it unknown, since the build can set the name on the command line.
    pub(crate) fn define(&mut self, ev: &MacroDirectiveEvent, active: Option<bool>, line: u32) {
        let MacroDirectiveEvent::Definition {
            defining,
            name,
            function_like,
            value,
            wraps_itself,
            ..
        } = ev
        else {
            return;
        };
        let prior = self.definitions.get(name).copied().unwrap_or_default();
        let is_macro = *defining && *function_like && !*wraps_itself;
        let now = if active == Some(true) || prior.is_macro == Some(is_macro) {
            Some(is_macro)
        } else {
            None
        };
        let next = MacroWalkDefinition {
            defined: if *defining {
                MacroTruth::or(prior.defined, active)
            } else {
                MacroTruth::and(prior.defined, MacroTruth::not(active))
            },
            value: if *defining && active == Some(true) { self.condition(value) } else { None },
            is_macro: now,
        };
        if next != prior {
            self.version += 1;
        }
        self.definitions.insert(name.clone(), next);
        if *function_like && self.macro_names.insert(name.clone()) {
            self.version += 1;
        }
        if name == self.watched {
            self.events.push((line, next.defined));
        }
    }
}
