//! `ScopeSearch::inherited_through`: a member inherited through a declaration's resolved supertype edges.

use std::collections::HashSet;

use crate::receiver_kind::ReceiverKind;
use crate::callable_first::callable_first;
use crate::header_of::header_of;
use crate::scope_search::ScopeSearch;
use crate::word_positions::word_positions;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use shared_model::NodeKind;

/// How many supertype levels the walk climbs.
const MAX_DEPTH: usize = 4;

/// `ty`'s resolved supertypes, in the order its header names them (unnamed ones last, in their order), fork
/// `supertypesOf` (`name-matcher.ts:14307-14318`).
fn supertypes_of(ty: &Node, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let mut supers = ctx.get_supertype_nodes(&ty.id);
    if supers.len() < 2 {
        return supers;
    }
    let header = header_of(ty, ctx).unwrap_or_default();
    supers.sort_by_key(|s| word_positions(&header, &s.name).first().copied().unwrap_or(usize::MAX));
    supers
}

impl<'a> ScopeSearch<'a> {
    /// The member `ty` inherits through its resolved extends/implements edges, breadth-first up to four levels (fork
    /// `inheritedThrough`, `name-matcher.ts:14319-14351`): a candidate a supertype declares in its own file. A class's
    /// concrete member answers at once; an interface's or protocol's, or an abstract one, only when no class further
    /// up implements it (SystemUI's `RotationContextButton` runs `ButtonDispatcher`'s `getCurrentView`, not
    /// `RotationButton`'s).
    pub(crate) fn inherited_through(&self, ty: &Node) -> Option<&'a Node> {
        let mut seen = HashSet::from([ty.id.clone()]);
        let mut frontier = vec![ty.clone()];
        let mut declared = None;
        for _ in 0..MAX_DEPTH {
            let mut next = Vec::new();
            for s in frontier.iter().flat_map(|t| supertypes_of(t, self.ctx)) {
                if !seen.insert(s.id.clone()) {
                    continue;
                }
                match self.declared_by(&s) {
                    Some((member, true)) => return Some(member),
                    Some((member, false)) => {
                        declared.get_or_insert(member);
                    }
                    None => {}
                }
                next.push(s);
            }
            if next.is_empty() {
                break;
            }
            frontier = next;
        }
        declared
    }

    /// The member the supertype `s` declares in its own file, callables first, and whether it is concrete (in a
    /// class, not abstract). A type named like the call is its constructor and declares none; a `super` call takes
    /// neither an abstract member nor an interface's or protocol's.
    fn declared_by(&self, s: &Node) -> Option<(&'a Node, bool)> {
        if s.name == self.r.reference_name {
            return None;
        }
        let abstract_only = matches!(s.kind, NodeKind::Interface | NodeKind::Protocol);
        let skips = |c: &Node| self.receiver == ReceiverKind::Super && (c.is_abstract == Some(true) || abstract_only);
        let own = self.by_owner.get(s.qualified_name.as_str()).into_iter().flatten().copied();
        let first = *callable_first(own.filter(|c| c.file_path == s.file_path && !skips(c))).first()?;
        Some((first, !abstract_only && first.is_abstract != Some(true)))
    }
}
