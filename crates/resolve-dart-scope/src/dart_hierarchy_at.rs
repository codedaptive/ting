//! `dart_hierarchy_at`: every type the classes around a Dart site are, by supertype distance.

use std::collections::HashMap;
use std::collections::VecDeque;

use crate::dart_supertypes_of::dart_supertypes_of;
use crate::dart_type_kinds::DART_TYPE_KINDS;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// How many types the walk records (fork `name-matcher.ts:5150`).
const HIERARCHY_CAP: usize = 40;

/// The types declared around `r` (distance 0) and every type they extend, mix in, implement or sit `on`, each by
/// its distance in supertype steps, breadth first; the walk stops once it holds 40 (fork `dartHierarchyAt`,
/// `name-matcher.ts:5137-5158`). Empty outside any type (`main`).
pub(crate) fn dart_hierarchy_at(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> HashMap<String, u32> {
    let mut depths = HashMap::new();
    let mut queue: VecDeque<(String, u32)> = ctx
        .get_nodes_in_file(&r.file_path)
        .into_iter()
        .filter(|n| DART_TYPE_KINDS.contains(&n.kind) && n.start_line <= r.line && n.end_line >= r.line)
        .map(|n| (n.name, 0))
        .collect();
    while depths.len() < HIERARCHY_CAP {
        let Some((name, depth)) = queue.pop_front() else {
            break;
        };
        if depths.contains_key(&name) {
            continue;
        }
        queue.extend(dart_supertypes_of(&name, ctx).into_iter().map(|sup| (sup, depth + 1)));
        depths.insert(name, depth);
    }
    depths
}
