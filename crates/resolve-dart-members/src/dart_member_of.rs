//! `dart_member_of`: the Dart member a value of a type reaches by name.

use std::cell::OnceCell;

use resolve_dart_scope::DART_EXTENSION_RANK;
use resolve_dart_scope::DART_TYPE_KINDS;
use resolve_dart_scope::is_dart_member;
use resolve_dart_library::in_same_dart_library;
use crate::dart_extension_decl::dart_extension_owner_of;
use crate::dart_lineage::dart_lineage;
use crate::dart_universal_rank::DART_UNIVERSAL_RANK;
use resolve_dart_members_lineage::DartLineage;
use crate::nearest_to_call::nearest_to_call;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node};

/// The Dart member `name` a value of type `type_name` reaches, as Dart finds it, and whether an extension adds it
/// (fork `dartMemberOf`, `name-matcher.ts:6302-6350`): the nearest one the type or a type of its lineage
/// (`dart_lineage`) declares, else one an extension `on` such a type adds, ranked `DART_EXTENSION_RANK` past that
/// type's depth, so an extension applies only where no instance member answers. An unnamed extension applies only in
/// its own library; an extension `on` a type parameter of its own reaches every type, at `DART_UNIVERSAL_RANK`, but
/// only a type the project declares, whose own members are known (a List's own `cast` is not `ObjectX`'s). `accept`
/// narrows the candidates (a read wants a getter); `min_depth` 1 skips the type's own members, as `super.` does. Ties
/// go to the call's own file, then the nearest directory (`nearest_to_call`).
pub fn dart_member_of(
    type_name: &str,
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    accept: &dyn Fn(&Node) -> bool,
    min_depth: u32,
) -> Option<(Node, bool)> {
    let lineage = dart_lineage(type_name, ctx, memo);
    let ranks = Ranks { type_name, r, ctx, memo, lineage: &lineage, min_depth, is_project_type: OnceCell::new() };
    let mut best: Vec<Node> = Vec::new();
    let mut best_rank = u32::MAX;
    for m in ctx.get_nodes_by_name(name) {
        if m.language != Language::Dart || !is_dart_member(&m) || !accept(&m) {
            continue;
        }
        let Some(rank) = ranks.of(&m) else {
            continue;
        };
        if rank < best_rank {
            best_rank = rank;
            best = vec![m];
        } else if rank == best_rank {
            best.push(m);
        }
    }
    nearest_to_call(best, r).map(|node| (node, best_rank >= DART_EXTENSION_RANK))
}

/// What ranking one candidate reads.
struct Ranks<'a> {
    type_name: &'a str,
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    memo: &'a ExactNameMemo,
    lineage: &'a DartLineage,
    min_depth: u32,
    /// Whether the project declares a Dart type named `type_name`, asked once, when a universal extension needs it.
    is_project_type: OnceCell<bool>,
}

impl Ranks<'_> {
    /// The rank of member `m`, lower nearer; `None` (the fork's Infinity) when the type does not reach it.
    fn of(&self, m: &Node) -> Option<u32> {
        let Some(extension) = dart_extension_owner_of(m, self.ctx, self.memo) else {
            let owner = m.qualified_name.rsplit_once("::").map_or("", |(path, _)| path);
            return self.depth_of(owner.rsplit("::").next().unwrap_or(owner));
        };
        if !extension.named && !in_same_dart_library(&self.r.file_path, &m.file_path, self.ctx, self.memo) {
            return None;
        }
        let on = if extension.universal {
            self.is_project_type().then_some(DART_UNIVERSAL_RANK)
        } else {
            extension.on.iter().filter_map(|t| self.depth_of(t)).min()
        };
        on.map(|on| DART_EXTENSION_RANK + on)
    }

    /// `t`'s depth in the lineage, `None` when it is not in it or nearer than `min_depth`. The lineage is scanned in
    /// order: it holds at most 40 types.
    fn depth_of(&self, t: &str) -> Option<u32> {
        self.lineage.get(t).copied().filter(|&depth| depth >= self.min_depth)
    }

    fn is_project_type(&self) -> bool {
        *self.is_project_type.get_or_init(|| {
            self.ctx
                .get_nodes_by_name(self.type_name)
                .iter()
                .any(|n| n.language == Language::Dart && DART_TYPE_KINDS.contains(&n.kind))
        })
    }
}
