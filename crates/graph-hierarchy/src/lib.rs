//! The type hierarchy: the fork's type-hierarchy.ts. What is above a type, what is below it (the fan a call
//! through it can land on), and which of its members redeclare an ancestor's, derived once for every surface.

pub mod build_type_hierarchy;
mod can_have_hierarchy;
pub mod count_implementers;
mod dispatch_min_implementers;
mod hierarchy_edge_kinds;
mod hierarchy_edges;
mod hierarchy_entry;
mod hierarchy_kinds;
mod hierarchy_relation;
mod level_order;
mod match_overrides;
mod max_ancestor_depth;
mod max_descendant_depth;
mod max_descendants;
mod override_match;
mod type_hierarchy;
mod type_hierarchy_override_of;
mod walk_ancestors;
mod walk_descendants;
pub use build_type_hierarchy::build_type_hierarchy;
pub use can_have_hierarchy::can_have_hierarchy;
pub use count_implementers::count_implementers;
pub use dispatch_min_implementers::DISPATCH_MIN_IMPLEMENTERS;
pub use hierarchy_edge_kinds::HIERARCHY_EDGE_KINDS;
pub use hierarchy_entry::HierarchyEntry;
pub use hierarchy_kinds::HIERARCHY_KINDS;
pub use hierarchy_relation::HierarchyRelation;
pub use max_ancestor_depth::MAX_ANCESTOR_DEPTH;
pub use max_descendant_depth::MAX_DESCENDANT_DEPTH;
pub use max_descendants::MAX_DESCENDANTS;
pub use override_match::OverrideMatch;
pub use type_hierarchy::TypeHierarchy;
