//! `member_check`: whether a method or function is an implementation (fork orphans.ts `findOrphans`, the
//! requirement rule, the indexed-conformance check and the external-conformance table), as `implementation_of`
//! judges it. Its result type, `MemberCheck`, is in member_check_kind.rs.

use super::implementation_of::Implementation;
use super::implementation_of::implementation_of;
use tool_orphans_graph::RunState;
use tool_orphans_model::OrphanNode;
use std::collections::HashMap;
use graph_data::GraphError;
use tool_orphans_graph::counted_uses;

/// `implementation_of`'s verdict for `s` as the exclusion chain reads it: any rule that held is `Implementation`;
/// `Unproven` keeps the external types found for `s`'s entry.
pub(super) fn member_check(
    st: &mut RunState<'_>,
    s: &OrphanNode,
    external_by_type: &HashMap<String, Vec<String>>,
) -> Result<MemberCheck, GraphError> {
    Ok(match implementation_of(st, s, external_by_type)? {
        Implementation::Unproven(external) => MemberCheck::Unproven(external),
        Implementation::Requirement(_) | Implementation::Indexed | Implementation::External => {
            MemberCheck::Implementation
        }
    })
}

/// What the implementation rules found for one candidate.
pub(super) enum MemberCheck {
    /// An implementation (or a requirement of a used container): excluded.
    Implementation,
    /// Not proven an implementation; with the external types its containing types conform to, when there are any.
    Unproven(Option<Vec<String>>),
}

/// Whether one of `s`'s containing types has a counted use.
pub(super) fn used_container(st: &mut RunState<'_>, s: &OrphanNode) -> bool {
    let types = st.containing.get(&s.id).cloned().unwrap_or_default();
    types.iter().any(|t| !counted_uses(st, t).is_empty())
}
