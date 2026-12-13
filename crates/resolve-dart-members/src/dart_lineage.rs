//! `dart_lineage`: a Dart type and every type above it, by supertype distance.

use std::collections::VecDeque;
use std::sync::{Arc, PoisonError};

use resolve_dart_scope::dart_supertypes_of;
use resolve_dart_members_lineage::DartLineage;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;

/// How many types a lineage records (fork `name-matcher.ts:6223`): the walk stops once it holds this many, so a deep
/// or cyclic hierarchy stays bounded.
const LINEAGE_CAP: usize = 40;

/// `type_name` (distance 0) and every type it extends, mixes in or implements, each by its shortest distance in
/// supertype steps, breadth first, in the order the walk finds them; the walk stops once it holds 40 (fork
/// `dartLineage`, `name-matcher.ts:6216-6231`). Kept in `memo` per type until `DartMemo::clear`; the walk runs with
/// the chain memo's lock released.
pub fn dart_lineage(type_name: &str, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> Arc<DartLineage> {
    if let Some(known) = memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).lineages.get(type_name) {
        return known.clone();
    }
    let mut depths = DartLineage::default();
    let mut queue = VecDeque::from([(type_name.to_owned(), 0u32)]);
    while depths.len() < LINEAGE_CAP {
        let Some((name, depth)) = queue.pop_front() else {
            break;
        };
        if depths.contains_key(&name) {
            continue;
        }
        queue.extend(dart_supertypes_of(&name, ctx).into_iter().map(|sup| (sup, depth + 1)));
        depths.push(name, depth);
    }
    let lineage = Arc::new(depths);
    memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).lineages.insert(type_name.to_owned(), lineage.clone());
    lineage
}
