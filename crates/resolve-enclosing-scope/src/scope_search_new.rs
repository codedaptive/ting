//! `ScopeSearch::new`: a reference's candidates indexed by the type that declares each.

use std::collections::HashMap;

use crate::receiver_kind::ReceiverKind;
use crate::scope_search::ScopeSearch;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

impl<'a> ScopeSearch<'a> {
    /// Indexes the `candidates` whose qualified name is `<owner>::<the reference's name>`, in their order.
    pub(crate) fn new(
        r: &'a UnresolvedRef,
        candidates: &[&'a Node],
        ctx: &'a dyn ResolutionContext,
        receiver: ReceiverKind,
    ) -> Self {
        let mut search = ScopeSearch { r, ctx, receiver, by_owner: HashMap::new(), by_owner_name: HashMap::new() };
        for &c in candidates {
            let Some((owner, member)) = c.qualified_name.rsplit_once("::").filter(|(owner, _)| !owner.is_empty())
            else {
                continue;
            };
            if member != r.reference_name {
                continue;
            }
            let simple = owner.rsplit_once("::").map_or(owner, |(_, simple)| simple);
            search.by_owner.entry(owner).or_default().push(c);
            search.by_owner_name.entry(simple).or_default().push(c);
        }
        search
    }
}
