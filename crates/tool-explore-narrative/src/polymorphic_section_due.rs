//! The "Interface dispatch" section prints only for an unfocused query naming at least two callables, as the fork does.

/// True when the narrative includes the interface-dispatch section: not focused, and two or more named callables.
pub(crate) fn polymorphic_section_due(named_callables: usize, focused: bool) -> bool {
    !focused && named_callables >= 2
}
