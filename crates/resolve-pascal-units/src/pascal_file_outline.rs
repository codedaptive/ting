//! `pascal_file_outline`: what the scope lookups need of a file's nodes, read once.

use std::rc::Rc;

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, NodeKind};

use resolve_pascal_routines::is_class_kind;
use resolve_pascal_outline::{FileOutline, PascalMemo};

/// The file's classes, its Pascal imports sorted by line then column, the unit routine column and whether a Pascal
/// module node heads it (the fork's `outlineOf`, pascal-scope.ts:817-838, and its `headed` set, :982-987). The
/// routine column is how far a unit's own routines are indented at most: in a file whose `unit` header the parser
/// lost (no module node), the members of a class it couldn't read come out as top-level functions indented deeper
/// than the unit's own, so the shallowest top-level function's column bounds them (pascal-scope.ts:807-815);
/// elsewhere it is `u32::MAX`, any.
pub(crate) fn pascal_file_outline(path: &str, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Rc<FileOutline> {
    let hit = memo.outlines.borrow().get(path).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let nodes = ctx.shared_nodes_in_file(path);
    let routine_column = if nodes.iter().any(|n| n.kind == NodeKind::Module) {
        u32::MAX
    } else {
        nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Function && !n.qualified_name.contains("::"))
            .map(|n| n.start_column)
            .min()
            .unwrap_or(u32::MAX)
    };
    let mut imports: Vec<_> =
        nodes.iter().filter(|n| n.kind == NodeKind::Import && n.language == Language::Pascal).cloned().collect();
    imports.sort_by_key(|n| (n.start_line, n.start_column));
    let outline = Rc::new(FileOutline {
        classes: nodes.iter().filter(|n| is_class_kind(n.kind)).cloned().collect(),
        imports,
        routine_column,
        headed: nodes.iter().any(|n| n.kind == NodeKind::Module && n.language == Language::Pascal),
    });
    memo.outlines.borrow_mut().insert(path.to_string(), Rc::clone(&outline));
    outline
}
