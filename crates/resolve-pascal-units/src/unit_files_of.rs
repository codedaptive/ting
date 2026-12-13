//! `unit_files_of`: the files one Pascal unit is made of.

use std::rc::Rc;

use resolve_base_model::context::ResolutionContext;

use crate::pascal_includer_of::pascal_includer_of;
use crate::pascal_includes_of::pascal_includes_of;
use resolve_pascal_outline::PascalMemo;

/// How many include files up an include file's unit is looked for (pascal-scope.ts:895).
const INCLUDER_HOPS: usize = 3;
/// The file count at which a unit's includes stop being followed; the last file read may add more
/// (pascal-scope.ts:901).
const MAX_UNIT_FILES: usize = 32;

/// The unit's own file, then the include files it pulls in, nested ones too, then `path` itself when it is none of
/// them (the fork's `unitFilesOf`, pascal-scope.ts:885-907). For an include file the unit is the one that includes
/// it, nearest it when several do, followed up to three includes.
pub(crate) fn unit_files_of(path: &str, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Rc<[String]> {
    let hit = memo.unit_file_sets.borrow().get(path).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let mut root = path.to_string();
    for _ in 0..INCLUDER_HOPS {
        if !root.to_ascii_lowercase().ends_with(".inc") {
            break;
        }
        match pascal_includer_of(&root, ctx, memo) {
            Some(up) if up != path => root = up,
            _ => break,
        }
    }
    let mut files = vec![root];
    let mut i = 0;
    while i < files.len() && files.len() < MAX_UNIT_FILES {
        for inc in pascal_includes_of(&files[i], ctx, memo).iter() {
            if !files.contains(inc) {
                files.push(inc.clone());
            }
        }
        i += 1;
    }
    if !files.iter().any(|f| f == path) {
        files.push(path.to_string());
    }
    let files: Rc<[String]> = files.into();
    memo.unit_file_sets.borrow_mut().insert(path.to_string(), Rc::clone(&files));
    files
}
