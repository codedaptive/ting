//! `swift_type_closure`: a Swift type and everything the project says it inherits.

use crate::max_swift_types::MAX_SWIFT_TYPES;
use crate::swift_decl_of::swift_decl_of;
use resolve_base_model::context::ResolutionContext;

/// A Swift type and every supertype and protocol the project says it has (`swift_decl_of`), transitively (fork
/// `swiftTypeClosure`).
pub(crate) fn swift_type_closure(type_name: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    let mut queue = vec![type_name.to_string()];
    let mut next = 0;
    while next < queue.len() && seen.len() < MAX_SWIFT_TYPES {
        let name = queue[next].clone();
        next += 1;
        if seen.contains(&name) {
            continue;
        }
        queue.extend(swift_decl_of(&name, ctx).0);
        seen.push(name);
    }
    seen
}
