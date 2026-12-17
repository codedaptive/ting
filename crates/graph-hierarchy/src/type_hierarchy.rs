//! `TypeHierarchy`: what is above a type, what is below it, and what a call through it reaches.

use ::shared_model::Node;

use super::hierarchy_entry::HierarchyEntry;
use super::override_match::OverrideMatch;

/// What `build_type_hierarchy` returns.
#[derive(Debug, Clone, PartialEq)]
pub struct TypeHierarchy {
    /// The type asked about.
    pub focus: Node,
    /// Supertypes, nearest first; within a level `extends` before `implements`, then by name, file, line.
    pub ancestors: Vec<HierarchyEntry>,
    /// Subtypes breadth-first (depth 1 complete before depth 2), each level ordered as `ancestors`.
    pub descendants: Vec<HierarchyEntry>,
    /// The true number of direct subtypes, whatever `descendants` was capped to.
    pub direct_subtypes: usize,
    /// Of `direct_subtypes`, those tied by `implements`.
    pub direct_implementers: usize,
    /// The downward walk hit `MAX_DESCENDANTS` or `MAX_DESCENDANT_DEPTH`: subtypes exist that are not listed.
    pub bounded: bool,
    /// `direct_implementers >= DISPATCH_MIN_IMPLEMENTERS`: a call through the type dispatches at runtime.
    pub polymorphic: bool,
    /// Members of the focus that redeclare an ancestor's, one per member id, in the focus's member order;
    /// `override_of` looks one up by member id.
    pub overrides: Vec<OverrideMatch>,
}
