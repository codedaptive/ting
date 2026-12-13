//! `objc_hierarchy_at`: the classes a message to `self` or `super` can reach.

use crate::objc_supertypes_of::objc_supertypes_of;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

/// The most classes a hierarchy walk visits: deep enough for any real chain, and a stop for a cyclic one.
const MAX_CLASSES: usize = 30;

/// The classes a message to `self` / `super` can reach (fork `objcHierarchyAt`): the class the reference is written in
/// first, then every class that one inherits from (`objc_supertypes_of`), breadth first. The class is the innermost
/// class node around the line; an `@implementation` whose range the index lost still names its class in its methods
/// (`SDWebImageDownloaderDecryptor::initWithBlock:`). `None` outside any class.
pub fn objc_hierarchy_at(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Vec<String>> {
    let in_file = ctx.get_nodes_in_file(&r.file_path);
    let around = |kind: NodeKind| {
        in_file
            .iter()
            .filter(move |c| c.kind == kind && c.start_line <= r.line && c.end_line >= r.line)
    };
    let here = around(NodeKind::Class)
        .min_by_key(|c| c.end_line - c.start_line)
        .map(|c| c.name.clone())
        .or_else(|| {
            around(NodeKind::Method)
                .find(|m| m.qualified_name.contains("::"))
                .and_then(|m| m.qualified_name.rsplit_once("::"))
                .map(|(owner, _)| owner.to_string())
        })?;
    let mut seen: Vec<String> = Vec::new();
    let mut queue = vec![here];
    let mut next = 0;
    while next < queue.len() && seen.len() < MAX_CLASSES {
        let name = queue[next].clone();
        next += 1;
        if seen.contains(&name) {
            continue;
        }
        queue.extend(objc_supertypes_of(&name, ctx));
        seen.push(name);
    }
    Some(seen)
}
