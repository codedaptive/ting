//! `vb_extension_for`: the extension method a VB.NET call on a typed value reaches.

use std::collections::HashSet;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::Node;

use resolve_vbnet_binding::{VbExtension, vb_bcl_instance_methods, vb_extension_of, vb_may_extend};
use resolve_vbnet_lookup::{vb_hierarchy, vb_supertypes_of, vb_types_named_at};
use resolve_vbnet_source::{VB_TYPE_KINDS, prefer_vb_project};
use resolve_vbnet_types::{VbType, is_vb_builtin, vb_type_key};

/// The extension method `method` called on a value of type `t` reaches (fork `extensionFor`,
/// vbnet-receivers.ts:1298-1345), `owners` being the project types `t` names. None when `t` has no owners and
/// .NET's table lists `method` (case aside) as one of `t`'s instance methods. Else, among the VB.NET extension
/// methods of that name: one declared for `t` itself, or (neither an array) for a name `t` goes by, at 0.85, the
/// first after `prefer_vb_project`; else the single one with a type parameter for its target or one `vb_may_extend`
/// allows, at 0.7, when the table knows `t` or `is_std_method` says `method` is no standard method name.
pub(crate) fn vb_extension_for(
    t: &VbType,
    owners: &[Node],
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    is_std_method: &dyn Fn(&str) -> bool,
) -> Option<ResolvedRef> {
    let lower = method.to_lowercase();
    let instance_methods = if owners.is_empty() { vb_bcl_instance_methods(t) } else { None };
    if instance_methods.is_some_and(|m| m.contains(&lower.as_str())) {
        return None;
    }
    let extensions: Vec<VbExtension> =
        ctx.shared_nodes_by_lower_name(&lower).iter().filter_map(|n| vb_extension_of(n, ctx)).collect();
    if extensions.is_empty() {
        return None;
    }
    let (names, open) = names_of(t, owners, ctx);
    let key = vb_type_key(t);
    let exact: Vec<Node> = extensions
        .iter()
        .filter(|e| {
            e.param.as_ref().is_some_and(|p| {
                vb_type_key(p) == key || (!t.array && !p.array && names.contains(&vb_type_key(p)))
            })
        })
        .map(|e| e.node.clone())
        .collect();
    if let Some(target) = prefer_vb_project(exact, r, ctx).first() {
        return Some(ResolvedRef::new(r, &target.id, 0.85, ResolvedBy::InstanceMethod));
    }
    let loose: Vec<&VbExtension> =
        extensions.iter().filter(|e| e.param.as_ref().is_none_or(|p| vb_may_extend(t, open, p))).collect();
    match loose.as_slice() {
        [only] if instance_methods.is_some() || !is_std_method(method) => {
            Some(ResolvedRef::new(r, &only.node.id, 0.7, ResolvedBy::InstanceMethod))
        }
        _ => None,
    }
}

/// Every name `t` goes by, lowercased (its own; each owner's hierarchy; their supertypes; the hierarchies of the
/// project types an `Implements` names), and whether one is an outside type, whose ancestry nothing here shows:
/// with no owners, any type but a built-in or an array; else a supertype naming no project type.
fn names_of(t: &VbType, owners: &[Node], ctx: &dyn ResolutionContext) -> (HashSet<String>, bool) {
    let mut names = HashSet::from([vb_type_key(&VbType { name: t.name.clone(), ..VbType::default() })]);
    let mut open = owners.is_empty() && !is_vb_builtin(t) && !t.array;
    for owner in owners {
        for ty in vb_hierarchy(owner, ctx) {
            names.insert(ty.name.to_lowercase());
            for sup in vb_supertypes_of(&ty, ctx) {
                names.insert(vb_type_key(&sup));
                let found = vb_types_named_at(&sup, ctx, &VB_TYPE_KINDS).owners;
                if found.is_empty() {
                    open = true;
                } else if sup.implemented {
                    for i in &found {
                        names.extend(vb_hierarchy(i, ctx).into_iter().map(|h| h.name.to_lowercase()));
                    }
                }
            }
        }
    }
    (names, open)
}
