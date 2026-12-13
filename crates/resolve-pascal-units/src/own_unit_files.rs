//! `own_unit_files`: the files whose declarations are a file's unit's own, the file first.

use std::rc::Rc;

use resolve_base_model::context::ResolutionContext;

use crate::unit_files_of::unit_files_of;
use resolve_pascal_outline::PascalMemo;

/// The unit's files (see `unit_files_of`) with `path` moved to the front, so code in `mormot.core.os.pas` sees a
/// variable `mormot.core.os.posix.inc` declares and that file's code sees the unit's (the fork's `ownUnitFiles`,
/// pascal-scope.ts:868-883).
pub(crate) fn own_unit_files(path: &str, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Rc<[String]> {
    let hit = memo.own_files.borrow().get(path).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let unit = unit_files_of(path, ctx, memo);
    let own: Rc<[String]> = if unit.first().is_some_and(|f| f == path) {
        unit
    } else {
        std::iter::once(path.to_string()).chain(unit.iter().filter(|f| *f != path).cloned()).collect()
    };
    memo.own_files.borrow_mut().insert(path.to_string(), Rc::clone(&own));
    own
}
