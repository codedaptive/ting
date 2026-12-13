//! `member_type_through_hierarchy`: the type a class or one of its supertypes declares a member with.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::class_head_supertypes::class_head_supertypes;
use crate::class_member_type::class_member_type;
use crate::class_type_parameters::class_type_parameters;
use crate::head_type_arguments::head_type_arguments;
use crate::is_member_class_kind::is_member_class_kind;
use crate::type_parameter_bound_in::type_parameter_bound_in;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// How many classes the walk reads (the fork's `seen.size < 8`).
const MAX_CLASSES: usize = 8;

/// The type `cls` declares a member `name` with, or the nearest supertype does, breadth first through the supertypes
/// its head names (fork `memberTypeThroughHierarchy`). Each inherited class carries what its type parameters stand
/// for in the class the walk came from, so a member typed by one (`protected TFixture Fixture`) is the argument the
/// subclass gave (`: IntegrationTest<DatabaseInitializer>`), else the parameter's bound, else `object`.
pub(crate) fn member_type_through_hierarchy(
    cls: &Node,
    name: &str,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut queue: VecDeque<(Node, HashMap<String, String>)> =
        VecDeque::from([(cls.clone(), HashMap::new())]);
    while seen.len() < MAX_CLASSES {
        let Some((ty, args)) = queue.pop_front() else {
            break;
        };
        if !seen.insert(ty.id.clone()) {
            continue;
        }
        if let Some(found) = class_member_type(&ty, name, ctx) {
            if ty.id == cls.id {
                return Some(found);
            }
            if let Some(given) = args.get(&found) {
                return Some(given.clone());
            }
            return match type_parameter_bound_in(&found, std::slice::from_ref(&ty), ctx) {
                None => Some(found),
                Some(bound) => Some(bound.unwrap_or_else(|| "object".to_string())),
            };
        }
        for sup in class_head_supertypes(&ty, ctx) {
            let given: Vec<String> = head_type_arguments(&ty, &sup, ctx)
                .into_iter()
                .map(|a| args.get(&a).cloned().unwrap_or(a))
                .collect();
            for decl in ctx.get_nodes_by_name(&sup) {
                if decl.language != ty.language || !is_member_class_kind(decl.kind) {
                    continue;
                }
                let params = class_type_parameters(&decl, ctx);
                let bound: HashMap<String, String> = params
                    .into_iter()
                    .zip(given.iter().cloned())
                    .filter(|(_, a)| !a.is_empty())
                    .collect();
                queue.push_back((decl, bound));
            }
        }
    }
    None
}
