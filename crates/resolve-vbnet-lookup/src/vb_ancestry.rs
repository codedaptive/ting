//! `vb_ancestry`: a VB.NET type and the project types it inherits, with their type arguments.

use std::collections::{HashMap, HashSet, VecDeque};

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use crate::vb_supertypes_of::vb_supertypes_of;
use crate::vb_type_parameters_of::vb_type_parameters_of;
use crate::vb_types_named_at::vb_types_named_at;
use crate::vb_ancestor::VbAncestor;
use resolve_vbnet_source::VB_TYPE_KINDS;
use resolve_vbnet_types::{VbType, vb_substitute};

/// How many types an ancestry lists at most.
const LIMIT: usize = 16;

/// `t` and the project types it inherits, nearest first, breadth first, at most 16, each qualified name (case aside)
/// once: a class's base classes, an interface's base interfaces, whose members are the type's own. Each carries what
/// its type parameters stand for there (`Inherits Checker(Of SiteSettings)` gives `t` -> `SiteSettings`, an argument
/// that is itself a parameter of the inheriting type substituted). An `Implements` supertype lends no members and is
/// skipped, as is a name that means different types (fork `ancestry`, vbnet-receivers.ts:554-602).
pub fn vb_ancestry(t: &Node, ctx: &dyn ResolutionContext) -> Vec<VbAncestor> {
    let mut out: Vec<VbAncestor> = Vec::new();
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([VbAncestor { node: t.clone(), args: HashMap::new() }]);
    while out.len() < LIMIT {
        let Some(current) = queue.pop_front() else {
            break;
        };
        if !seen.insert(current.node.qualified_name.to_lowercase()) {
            continue;
        }
        for sup in vb_supertypes_of(&current.node, ctx).iter().filter(|s| !s.implemented) {
            let found = vb_types_named_at(sup, ctx, &VB_TYPE_KINDS);
            if found.ambiguous {
                continue;
            }
            let given: Vec<VbType> =
                sup.args.iter().flatten().map(|a| vb_substitute(a, &current.args)).collect();
            for base in found.owners {
                let args = vb_type_parameters_of(&base, ctx).into_iter().map(|(p, _)| p).zip(given.iter().cloned());
                queue.push_back(VbAncestor { args: args.collect(), node: base });
            }
        }
        out.push(current);
    }
    out
}
