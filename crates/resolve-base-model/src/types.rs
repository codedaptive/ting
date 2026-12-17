//! The resolver's types (fork `src/resolution/types.ts`) and the small predicates over them.

pub mod crosses_code_boundary;
mod import_mapping;
pub mod is_case_insensitive_language;
pub mod is_importable_kind;
pub mod is_inheritance_ref;
pub mod is_supertype_target;
mod resolution_result;
mod resolved_by;
mod resolved_ref;
pub mod same_language_family;
mod unresolved_ref;
pub use resolved_ref::AlsoTarget;
pub use crosses_code_boundary::crosses_code_boundary;
pub use import_mapping::ImportMapping;
pub use is_case_insensitive_language::is_case_insensitive_language;
pub use is_importable_kind::is_importable_kind;
pub use is_inheritance_ref::is_inheritance_ref;
pub use is_supertype_target::is_supertype_target;
pub use import_mapping::ReExport;
pub use resolution_result::ResolutionResult;
pub use resolution_result::ResolutionStats;
pub use resolved_by::ResolvedBy;
pub use resolved_ref::ResolvedRef;
pub use same_language_family::same_language_family;
pub use same_language_family::same_ranking_language;
pub use unresolved_ref::UnresolvedRef;

/// A function or method can be the target of a direct call.
pub fn is_callable(kind: shared_model::NodeKind) -> bool {
    matches!(kind, shared_model::NodeKind::Function | shared_model::NodeKind::Method)
}
