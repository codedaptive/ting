//! `ScopeSearch`: the candidates `match_enclosing_scope_member` walks, keyed by the type that declares each.

use std::collections::HashMap;

use crate::receiver_kind::ReceiverKind;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// One reference's search through the scopes it is written in (fork `name-matcher.ts:14264-14277`): its candidates
/// that are members named exactly the reference's name, indexed once, since a ubiquitous name (`get`, `init`) can
/// bring thousands and the walk asks about several scopes and supertypes.
pub(crate) struct ScopeSearch<'a> {
    pub(crate) r: &'a UnresolvedRef,
    pub(crate) ctx: &'a dyn ResolutionContext,
    pub(crate) receiver: ReceiverKind,
    /// By the owner's qualified name (`a::Owner` for `a::Owner::name`).
    pub(crate) by_owner: HashMap<&'a str, Vec<&'a Node>>,
    /// By the owner's simple name (`Owner` for `a::Owner::name`).
    pub(crate) by_owner_name: HashMap<&'a str, Vec<&'a Node>>,
}
