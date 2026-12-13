//! `dart_member_depth`: how far a Dart member's owner is from the classes around a site.

use std::collections::HashMap;

use crate::dart_head_of::DartHead;
use crate::dart_type_kinds::DART_TYPE_KINDS;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// Past any real member's depth: an extension member applies only when no instance member does (fork
/// `DART_EXTENSION_RANK`, `name-matcher.ts:5131`).
pub const DART_EXTENSION_RANK: u32 = 1000;

/// How many supertype steps separate the classes around a Dart site, `hierarchy` (`dart_hierarchy_at`), from the
/// owner of `method` (fork `dartMemberDepth`, `name-matcher.ts:5113-5128`): 0 for an unowned member, the owner's
/// distance when it is in the hierarchy, and `None` (the fork's Infinity) when it is not. An extension's member is
/// in scope when the extension is `on` a type of the hierarchy (a bare `requireElement()` inside a notifier is the
/// `on AnyNotifier` extension's), and ranks 1000 past that type's distance, after every real member.
pub(crate) fn dart_member_depth(method: &Node, hierarchy: &HashMap<String, u32>, ctx: &dyn ResolutionContext) -> Option<u32> {
    let Some((path, _)) = method.qualified_name.rsplit_once("::") else {
        return Some(0);
    };
    let owner = path.rsplit("::").next().unwrap_or(path);
    if let Some(&own) = hierarchy.get(owner) {
        return Some(own);
    }
    let decl = ctx.get_nodes_in_file(&method.file_path).into_iter().find(|n| {
        n.name == owner
            && DART_TYPE_KINDS.contains(&n.kind)
            && n.start_line <= method.start_line
            && n.end_line >= method.end_line
    })?;
    let head = DartHead::of(&decl, ctx);
    if !head.extension {
        return None;
    }
    let on = head.supers.iter().filter_map(|t| hierarchy.get(t)).min()?;
    Some(DART_EXTENSION_RANK + on)
}
