//! `scala_enclosing_types`: the types whose members a bare Scala name sees from where it is written.

use std::collections::HashSet;
use std::collections::VecDeque;

use crate::scala_anonymous_bases::scala_anonymous_bases;
use crate::scala_supertypes_of::scala_supertypes_of;
use crate::scala_type_kinds::SCALA_TYPE_KINDS;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// How many type names the walk visits (fork `name-matcher.ts:7720`).
const TYPE_CAP: usize = 60;

/// The names of the types around `r`, of the anonymous classes it sits in (`scala_anonymous_bases`), and of their
/// `extends` / `with` supertypes, transitively, breadth first: the first 60 visited (fork `name-matcher.ts:7714-7727`).
/// A member is in scope when its owner is one of them. `None` when no type declaration holds `r`'s line: a
/// top-level site, where the fork keeps every member.
pub fn scala_enclosing_types(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<HashSet<String>> {
    let around: Vec<String> = ctx
        .get_nodes_in_file(&r.file_path)
        .into_iter()
        .filter(|t| SCALA_TYPE_KINDS.contains(&t.kind) && t.start_line <= r.line && t.end_line >= r.line)
        .map(|t| t.name)
        .collect();
    if around.is_empty() {
        return None;
    }
    let mut queue: VecDeque<String> = around.into_iter().chain(scala_anonymous_bases(r, ctx)).collect();
    let mut seen = HashSet::new();
    while seen.len() < TYPE_CAP {
        let Some(type_name) = queue.pop_front() else {
            break;
        };
        if seen.insert(type_name.clone()) {
            queue.extend(scala_supertypes_of(&type_name, ctx));
        }
    }
    Some(seen)
}
