//! `ScopeSearch::inherited_by_name`: a member inherited through supertype names.

use resolve_method_on_type::TypeSearch;
use std::collections::HashSet;

use crate::receiver_kind::ReceiverKind;
use crate::callable_first::callable_first;
use crate::is_member_owner_kind::is_member_owner_kind;
use crate::scope_search::ScopeSearch;
use resolve_method_on_type::supertype_names;
use resolve_type_memo::SwiftMemo;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use shared_model::NodeKind;

/// How many supertype levels the walk climbs.
const MAX_DEPTH: usize = 4;

/// Whether `member`'s owner is an interface or protocol somewhere in the index (fork `isInterfaceMember`,
/// `name-matcher.ts:14469-14472`).
fn is_interface_member(member: &Node, ctx: &dyn ResolutionContext) -> bool {
    member.qualified_name.rsplit_once("::").filter(|(owner, _)| !owner.is_empty()).is_some_and(|(owner, _)| {
        ctx.get_nodes_by_qualified_name(owner)
            .iter()
            .any(|n| matches!(n.kind, NodeKind::Interface | NodeKind::Protocol))
    })
}

impl<'a> ScopeSearch<'a> {
    /// The member the type `type_name` inherits by supertype name, breadth-first up to four levels from
    /// `first_supers`, its own supertypes (fork `inherited`, `name-matcher.ts:14352-14385`; later levels from
    /// `supertype_names`). A supertype answers through the candidates its simple name owns: of the reference's own
    /// language when that language declares a type of the name (Scala `Results` is not Java's `play.mvc.Results`),
    /// never an abstract or interface member for `super`. Overloads in one file answer with the first; copies in
    /// several files answer only with the caller's own, else nothing.
    pub fn inherited_by_name(&self, first_supers: &[String], type_name: &str) -> Option<&'a Node> {
        let swift = SwiftMemo::default();
        let mut frontier = vec![type_name.to_owned()];
        let mut seen = HashSet::from([type_name.to_owned()]);
        for depth in 0..MAX_DEPTH {
            let mut next = Vec::new();
            for t in &frontier {
                let supers = if depth == 0 {
                    first_supers.to_vec()
                } else {
                    supertype_names(t, self.r.language, self.ctx, TypeSearch { memo: &swift, resolver: None })
                };
                for s in supers {
                    if !seen.insert(s.clone()) {
                        continue;
                    }
                    next.push(s.clone());
                    if let Some(answer) = self.owned_by_name(&s) {
                        return answer;
                    }
                }
            }
            if next.is_empty() {
                break;
            }
            frontier = next;
        }
        None
    }

    /// What the supertype named `s` answers: `None` to go on (it is the constructor's name, owns no candidate, or none
    /// is eligible); else the walk's result.
    fn owned_by_name(&self, s: &str) -> Option<Option<&'a Node>> {
        let r = self.r;
        if s == r.reference_name {
            return None;
        }
        let owned = self.by_owner_name.get(s)?;
        let own_language =
            self.ctx.get_nodes_by_name(s).iter().any(|n| is_member_owner_kind(n.kind) && n.language == r.language);
        let found = callable_first(owned.iter().copied().filter(|c| {
            (!own_language || c.language == r.language)
                && !(self.receiver == ReceiverKind::Super
                    && (c.is_abstract == Some(true) || is_interface_member(c, self.ctx)))
        }));
        let first = *found.first()?;
        if found.iter().all(|c| c.file_path == first.file_path) {
            return Some(Some(first));
        }
        Some(found.iter().find(|c| c.file_path == r.file_path).copied())
    }
}
