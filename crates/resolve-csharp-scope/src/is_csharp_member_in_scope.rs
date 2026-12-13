//! `is_csharp_member_in_scope`: whether a bare C# name can mean a member.

use std::collections::{HashSet, VecDeque};

use crate::csharp_static_usings::csharp_static_usings;
use crate::csharp_supertypes_of::csharp_supertypes_of;
use resolve_name_memo::has_no_receiver_on_line;
use crate::is_csharp_member_kind::is_csharp_member_kind;
use crate::is_csharp_member_kind::is_csharp_type_kind;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// How many type names the walk up from the types around a name visits at most (fork `name-matcher.ts:7953`).
const MAX_SCOPE_TYPES: usize = 40;

/// The last segment of `path` split at `::` and `.` (fork `name-matcher.ts:7944`).
fn last_segment(path: &str) -> &str {
    let after_colons = path.rfind("::").map_or(0, |at| at + 2);
    let after_dot = path.rfind('.').map_or(0, |at| at + 1);
    &path[after_colons.max(after_dot)..]
}

/// Fork `isCsharpMemberInScope` (`name-matcher.ts:7940-7961`): whether a bare C# name (`TestContext`, `Helper()`) can
/// mean the member `n`. A member with an owner, named where `r` shows no receiver, is in scope when its owner (the
/// last name before its last `::`) is a static-using type of `r`'s file, or one of the C# types around `r` or their
/// supertypes, walked breadth first over at most `MAX_SCOPE_TYPES` names. Not a member, no owner, a receiver on the
/// line, or no type around `r` (its declaration was not recovered): not judged.
pub fn is_csharp_member_in_scope(
    n: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    if !is_csharp_member_kind(n.kind) {
        return true;
    }
    let Some((path, _)) = n.qualified_name.rsplit_once("::") else {
        return true;
    };
    if !has_no_receiver_on_line(r, ctx, memo) {
        return true;
    }
    let owner = last_segment(path);
    if csharp_static_usings(&r.file_path, ctx, memo).contains(owner) {
        return true;
    }
    let mut queue: VecDeque<String> = ctx
        .get_nodes_in_file(&r.file_path)
        .into_iter()
        .filter(|t| is_csharp_type_kind(t.kind) && t.start_line <= r.line && t.end_line >= r.line)
        .map(|t| t.name)
        .collect();
    if queue.is_empty() {
        return true;
    }
    let mut seen = HashSet::new();
    while seen.len() < MAX_SCOPE_TYPES {
        let Some(name) = queue.pop_front() else {
            break;
        };
        if name == owner {
            return true;
        }
        if seen.insert(name.clone()) {
            queue.extend(csharp_supertypes_of(&name, ctx, memo).iter().cloned());
        }
    }
    false
}
