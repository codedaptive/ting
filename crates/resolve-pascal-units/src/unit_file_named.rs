//! `unit_file_named`: the file of the Pascal unit a name names.

use resolve_base_model::context::ResolutionContext;
use shared_model::NodeKind;

use crate::nearest_file::nearest_file;
use crate::pascal_file_outline::pascal_file_outline;
use resolve_pascal_outline::{PascalMemo, pascal_named};
use crate::pascal_project_files::pascal_project_files;

/// The file of the unit named `lower`, nearest `from_file` when several units share the name (the fork's
/// `unitFileNamed`, pascal-scope.ts:970-999). A unit is a Pascal module node's file, or a `.pas` file of that base
/// name with no module node: Delphi names a unit's file after it, so one whose `unit` header the parser lost to an
/// error is the unit its file names. Module files come first, then those `.pas` files, as the fork's map holds them.
pub fn unit_file_named(lower: &str, from_file: &str, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Option<String> {
    let key = format!("{from_file}|{lower}");
    let hit = memo.unit_files.borrow().get(&key).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let mut units: Vec<String> = pascal_named(lower, ctx, memo)
        .iter()
        .filter(|n| n.kind == NodeKind::Module)
        .map(|n| n.file_path.clone())
        .collect();
    if let Some(files) = pascal_project_files(ctx, memo).get(&format!("{lower}.pas")) {
        units.extend(files.iter().filter(|f| !pascal_file_outline(f, ctx, memo).headed).cloned());
    }
    let file = nearest_file(&units, from_file);
    memo.unit_files.borrow_mut().insert(key, file.clone());
    file
}
