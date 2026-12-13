//! `VueLayout`: the component a route entry names (fork frameworks/vue-router.ts:89-92).
//! A type-only unit: it has no function of its own, so no sibling test.

/// A component by name (an identifier, or the file-name tail of a lazy import) and, for a lazy import, the
/// specifier it imports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VueLayout {
    pub(crate) component: String,
    pub(crate) spec: Option<String>,
}
