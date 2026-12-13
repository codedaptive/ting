//! `OverrideMatch`: a member of the focus that redeclares an ancestor's member.

use super::hierarchy_relation::HierarchyRelation;

/// A name match of a focus member against the nearest ancestor that declares the same name. A match, not an
/// `overrides` edge: nothing in the engine writes one, and signatures are not compared.
#[derive(Debug, Clone, PartialEq)]
pub struct OverrideMatch {
    /// The member on the focus.
    pub member_id: String,
    /// The member it redeclares.
    pub base_id: String,
    /// The ancestor type that declares `base_id`.
    pub base_type_id: String,
    /// That ancestor's name.
    pub base_type_name: String,
    /// How the focus reaches that ancestor; `implements` reads as "satisfies".
    pub relation: HierarchyRelation,
}
