//! `used_unit_files`: the files of the units a Pascal file uses.

use std::rc::Rc;

use resolve_base_model::context::ResolutionContext;

use crate::pascal_file_outline::pascal_file_outline;
use crate::unit_file_named::unit_file_named;
use crate::unit_files_of::unit_files_of;
use resolve_pascal_outline::PascalMemo;

/// The files of the units `from_file`'s unit uses, in the order its `uses` clauses name them, each once and none of
/// the unit's own: the clauses of the unit's file, then of the files it includes, since mORMot's `.inc` files open
/// the unit's implementation with one (the fork's `usedUnitFiles`, pascal-scope.ts:840-857).
pub fn used_unit_files(from_file: &str, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Rc<[String]> {
    let hit = memo.used_files.borrow().get(from_file).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let unit = unit_files_of(from_file, ctx, memo);
    let mut files: Vec<String> = Vec::new();
    for own in unit.iter() {
        for import in &pascal_file_outline(own, ctx, memo).imports {
            if let Some(file) = unit_file_named(&import.name.to_lowercase(), own, ctx, memo) {
                if !unit.contains(&file) && !files.contains(&file) {
                    files.push(file);
                }
            }
        }
    }
    let files: Rc<[String]> = files.into();
    memo.used_files.borrow_mut().insert(from_file.to_string(), Rc::clone(&files));
    files
}
