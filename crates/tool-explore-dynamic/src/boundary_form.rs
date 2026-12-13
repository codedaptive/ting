//! A deterministic dynamic-dispatch shape and its language gate.
pub(super) struct BoundaryForm {
    pub form: &'static str,
    pub label: &'static str,
    pub languages: &'static [&'static str],
    pub pattern: &'static str,
    pub key_window: usize,
}
