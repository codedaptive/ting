//! `VueRouteEntry`: one route a routes table declares (fork frameworks/vue-router.ts:75-87).
//! A type-only unit: it has no function of its own, so no sibling test.

use crate::vue_layout::VueLayout;

/// A route: its full `path` (a child's joined onto its parents'), the `name` `router.push({ name })` uses, the
/// `component` it renders and, for a lazy `() => import(…)`, the `spec` imported, the parent routes' components it
/// renders inside (outermost first), and the 1-based line of its `path` field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VueRouteEntry {
    pub(crate) path: String,
    pub(crate) name: Option<String>,
    pub(crate) component: Option<String>,
    pub(crate) spec: Option<String>,
    pub(crate) layouts: Vec<VueLayout>,
    pub(crate) line: u32,
}
