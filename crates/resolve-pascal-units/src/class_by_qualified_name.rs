//! `class_by_qualified_name`: the class an implementation header names.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node};

use crate::class_named::class_named;
use resolve_pascal_routines::{is_class_kind, strip_generic_args};
use resolve_pascal_outline::{PascalMemo, longest_declaration};
use crate::own_unit_files::own_unit_files;
use crate::pascal_file_outline::pascal_file_outline;

/// The class (or record) `qualified_name` names (`TOuter::TInner`), as `file_path` sees it (the fork's
/// `classByQualifiedName`, pascal-scope.ts:693-713): of the unit's own files in order, the first that declares it
/// by that exact name, or by that name whatever its case and generic parameters; else any Pascal class of the exact
/// name; else the class its last part names (see `class_named`). The longest declaration wins in each.
pub fn class_by_qualified_name(
    qualified_name: &str,
    file_path: &str,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<Node> {
    let key = format!("{file_path}|{qualified_name}");
    let hit = memo.class_by_qn.borrow().get(&key).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let exact: Vec<Node> = ctx
        .get_nodes_by_qualified_name(qualified_name)
        .into_iter()
        .filter(|n| n.language == Language::Pascal && is_class_kind(n.kind))
        .collect();
    let lower = qualified_name.to_lowercase();
    let in_unit = own_unit_files(file_path, ctx, memo).iter().find_map(|file| {
        longest_declaration(exact.iter().filter(|n| &n.file_path == file)).cloned().or_else(|| {
            let outline = pascal_file_outline(file, ctx, memo);
            longest_declaration(
                outline.classes.iter().filter(|n| strip_generic_args(&n.qualified_name).to_lowercase() == lower),
            )
            .cloned()
        })
    });
    let cls = in_unit.or_else(|| longest_declaration(&exact).cloned()).or_else(|| {
        let last = qualified_name.rsplit("::").next().unwrap_or(qualified_name);
        class_named(last, file_path, 0, ctx, memo)
    });
    memo.class_by_qn.borrow_mut().insert(key, cls.clone());
    cls
}
