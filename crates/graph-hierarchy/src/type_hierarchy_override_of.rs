//! `TypeHierarchy::override_of`: the override match of one focus member.

use super::override_match::OverrideMatch;
use super::type_hierarchy::TypeHierarchy;

impl TypeHierarchy {
    /// The match for the focus member `member_id`, when it redeclares an ancestor's member.
    pub fn override_of(&self, member_id: &str) -> Option<&OverrideMatch> {
        self.overrides.iter().find(|m| m.member_id == member_id)
    }
}
