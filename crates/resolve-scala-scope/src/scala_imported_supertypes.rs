//! `scala_imported_supertypes`: the supertypes of what a Scala file imports wholesale or sits in.

use std::collections::HashSet;
use std::collections::VecDeque;

use crate::scala_package_clauses::scala_package_clauses;
use crate::scala_package_objects::scala_package_objects;
use resolve_scala_types::scala_supertypes_of;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;

/// How many supertypes the walk collects before it stops (fork `name-matcher.ts:7890`).
const SUPERTYPE_CAP: usize = 120;

/// Every supertype, transitively, of the objects a Scala file imports wholesale (`owners`, `import Obj._`) and of
/// the package objects of the packages its `source` sits in (fork `scalaImportedSupertypes`,
/// `name-matcher.ts:7880-7898`): `import sttp.client4._`, or code in `package sttp.client4`, sees
/// `package object client4 extends SttpApi`'s members, so `SttpApi` is listed. The walk stops once it holds 120.
/// The project's package objects are read only when there is something to walk from, and once per `memo`.
pub(crate) fn scala_imported_supertypes(
    source: &str,
    owners: &[String],
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> HashSet<String> {
    let mut seen = HashSet::new();
    let mut queue: VecDeque<String> = owners.iter().cloned().collect();
    queue.extend(scala_package_clauses(source).into_iter().flat_map(|c| c.split('.')).map(str::to_owned));
    if queue.is_empty() {
        return seen;
    }
    let package_objects = memo.package_objects(|| scala_package_objects(ctx, memo));
    while seen.len() < SUPERTYPE_CAP {
        let Some(type_name) = queue.pop_front() else {
            break;
        };
        let objects = package_objects.get(&type_name).into_iter().flatten().cloned();
        for sup in scala_supertypes_of(&type_name, ctx).into_iter().chain(objects) {
            if seen.insert(sup.clone()) {
                queue.push_back(sup);
            }
        }
    }
    seen
}
