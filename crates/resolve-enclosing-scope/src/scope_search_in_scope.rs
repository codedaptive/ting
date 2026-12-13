//! `ScopeSearch::in_scope`: one scope of the walk out from the caller.

use std::ops::ControlFlow;

use crate::receiver_kind::ReceiverKind;
use crate::callable_first::callable_first;
use crate::declares_supertype::declares_supertype;
use crate::direct_supertypes::direct_supertypes;
use crate::header_of::header_of;
use crate::is_member_owner_kind::is_member_owner_kind;
use crate::scope_search::ScopeSearch;
use resolve_method_on_type::supertype_names;
use resolve_type_memo::SwiftMemo;
use resolve_base_model::types::same_language_family;
use shared_model::Node;
use shared_model::NodeKind;

impl<'a> ScopeSearch<'a> {
    /// What the qualified scope `scope` (simple name `simple`) answers for the call (fork `name-matcher.ts:14390-14419`):
    /// `Break` with the member it declares or inherits, `Break(None)` where the walk must stop without one, or
    /// `Continue` to the scope outside it. A scope no type declares is a function: only a bare call sees its local
    /// functions. A type gives its own member first (not for `super`), then one it inherits through the enclosing
    /// declaration's resolved supertypes, else by supertype name; `this`/`self`/`super` stop at the innermost type,
    /// and a bare call stops too at a type whose header declares a supertype the index does not have (an Android
    /// `View`), which may declare the name.
    pub fn in_scope(&self, scope: &str, simple: &str) -> ControlFlow<Option<&'a Node>> {
        let decls = self.types_named(scope);
        if decls.is_empty() {
            return match self.local_function(scope) {
                Some(found) => ControlFlow::Break(Some(found)),
                None => ControlFlow::Continue(()),
            };
        }
        if self.receiver != ReceiverKind::Super {
            if let Some(own) = self.pick(scope, decls.len() == 1) {
                return ControlFlow::Break(Some(own));
            }
        }
        let view = self.in_view(decls);
        let header = view.iter().map(|d| header_of(d, self.ctx)).collect::<Option<String>>();
        let all = supertype_names(simple, self.r.language, self.ctx, resolve_method_on_type::TypeSearch { memo: &SwiftMemo::default(), resolver: None });
        let supers = direct_supertypes(all, header.as_deref());
        let decl = match view.as_slice() {
            [only] => Some(only),
            _ => None,
        };
        if let Some(found) =
            decl.and_then(|d| self.inherited_through(d)).or_else(|| self.inherited_by_name(&supers, simple))
        {
            return ControlFlow::Break(Some(found));
        }
        if self.receiver != ReceiverKind::Bare || (supers.is_empty() && declares_supertype(simple, header.as_deref())) {
            return ControlFlow::Break(None);
        }
        ControlFlow::Continue(())
    }

    /// A bare call's local function (or method) of the enclosing function `scope`, in the caller's file.
    fn local_function(&self, scope: &str) -> Option<&'a Node> {
        if self.receiver != ReceiverKind::Bare {
            return None;
        }
        self.members(scope)
            .into_iter()
            .find(|c| c.file_path == self.r.file_path && matches!(c.kind, NodeKind::Method | NodeKind::Function))
    }

    /// `owner`'s members of the name, callables first; none for `Owner::Owner`, a constructor: a bare `Owner(...)`
    /// builds an instance, it calls no inherited or enclosing member.
    fn members(&self, owner: &str) -> Vec<&'a Node> {
        let name = self.r.reference_name.as_str();
        if owner == name || owner.strip_suffix(name).is_some_and(|rest| rest.ends_with("::")) {
            return Vec::new();
        }
        callable_first(self.by_owner.get(owner).into_iter().flatten().copied())
    }

    /// The member-owning types of the reference's language family with qualified name `qualified`.
    fn types_named(&self, qualified: &str) -> Vec<Node> {
        self.ctx
            .get_nodes_by_qualified_name(qualified)
            .into_iter()
            .filter(|n| is_member_owner_kind(n.kind) && same_language_family(n.language, self.r.language))
            .collect()
    }

    /// One member of the type `owner`: the caller's file first; another file only when `single_type`, one type in the
    /// index carrying that qualified name.
    fn pick(&self, owner: &str, single_type: bool) -> Option<&'a Node> {
        let found = self.members(owner);
        found
            .iter()
            .find(|c| c.file_path == self.r.file_path)
            .or_else(|| found.first().filter(|_| single_type))
            .copied()
    }

    /// The declarations a scope's header is read from: the last of `decls` enclosing the call, else all of them.
    fn in_view(&self, decls: Vec<Node>) -> Vec<Node> {
        let r = self.r;
        let enclosing = decls
            .iter()
            .rfind(|n| n.file_path == r.file_path && n.start_line <= r.line && n.end_line >= r.line)
            .cloned();
        enclosing.map_or(decls, |n| vec![n])
    }
}
