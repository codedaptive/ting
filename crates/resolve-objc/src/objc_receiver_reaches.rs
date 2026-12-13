//! `objc_receiver_reaches`: does an Objective-C receiver's type own a method, in its hierarchy?

use std::collections::HashSet;
use std::collections::VecDeque;

use resolve_objc_members::objc_declared_property_types;
use resolve_objc_members::objc_supertypes_of;
use resolve_base_model::context::ResolutionContext;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// Classes the walk up the hierarchy visits before it gives up (the fork's bound).
const MAX_SEEN: usize = 40;

/// Whether `method`'s owner (its qualified name before the last `::`) is the receiver's type or one of its
/// superclasses (fork `objcReceiverReaches`, name-matcher.ts:8431-8449): the receiver names a project Objective-C
/// class (`[AllTypesObject objectsInRealm:…]`, a class method inherited from RLMObject), or is dotted and its last
/// link is a property whose `@property … Type *name` declarations give such a type (`managed.anyDataObj` to RLMSet,
/// `objc_declared_property_types`). The superclasses come from `objc_supertypes_of`, breadth first, over at most 40
/// classes.
pub fn objc_receiver_reaches(receiver: &str, method: &Node, ctx: &dyn ResolutionContext) -> bool {
    let Some((owner, _)) = method.qualified_name.rsplit_once("::") else {
        return false;
    };
    let mut queue: VecDeque<String> = start_types(receiver, ctx).into();
    let mut seen: HashSet<String> = HashSet::new();
    while seen.len() < MAX_SEEN {
        let Some(name) = queue.pop_front() else {
            return false;
        };
        if !seen.insert(name.clone()) {
            continue;
        }
        if name == owner {
            return true;
        }
        queue.extend(objc_supertypes_of(&name, ctx));
    }
    false
}

/// The types the walk starts from: a capitalized one-word receiver naming a project Objective-C class, itself; a
/// dotted receiver, its last link's declared property types; else none.
fn start_types(receiver: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let capitalized = receiver.starts_with(|c: char| c.is_ascii_uppercase())
        && receiver.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if capitalized {
        let is_class = ctx
            .get_nodes_by_name(receiver)
            .iter()
            .any(|n| n.kind == NodeKind::Class && n.language == Language::Objc);
        return if is_class { vec![receiver.to_string()] } else { Vec::new() };
    }
    match receiver.rsplit_once('.') {
        Some((_, last)) => objc_declared_property_types(last, ctx),
        None => Vec::new(),
    }
}
