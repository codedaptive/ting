//! `is_unexported_module_binding`: whether a candidate is a top-level binding its ES module does not export.

use std::sync::{Arc, PoisonError};

use crate::esm_export_list::esm_export_list;
use resolve_base_cache::has_match;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use shared_model::NodeKind;

/// Fork `ESM_BINDING_KINDS` (`name-matcher.ts:2144`): the kinds a module-level statement declares.
fn is_esm_binding_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Function
            | NodeKind::Variable
            | NodeKind::Constant
            | NodeKind::Class
            | NodeKind::Interface
            | NodeKind::TypeAlias
            | NodeKind::Enum
            | NodeKind::Component
    )
}

/// Whether `candidate` is a top-level binding of an ES module that the module does not export (fork
/// `isUnexportedModuleBinding`, `name-matcher.ts:2144-2203`): declared without `export`, absent from the file's export
/// lists, and written by a declaration statement of its own on its line (`function`, `const`, `class`, …). Exported
/// nodes, other kinds, members (a `::` in the qualified name), `.d.ts` files, classic scripts, CommonJS and
/// `declare global` files, and a binding a line says `export` for or that is not a statement (`globalThis.X = class X`,
/// an object literal's member) are not. Each file's export lists (`esm_export_list`) are kept in `memo`.
pub fn is_unexported_module_binding(
    candidate: &Node,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    if candidate.is_exported == Some(true) || !is_esm_binding_kind(candidate.kind) {
        return false;
    }
    if candidate.qualified_name.contains("::") || has_match(r"\.d\.[cm]?ts$", &candidate.file_path) {
        return false;
    }
    let file = memo.file(ctx, &candidate.file_path);
    let known = memo.esm_export_lists.lock().unwrap_or_else(PoisonError::into_inner).get(&candidate.file_path).cloned();
    let exports = known.unwrap_or_else(|| {
        let scanned = esm_export_list(file.as_ref().map_or("", |f| f.text.as_str())).map(Arc::new);
        let lists = &memo.esm_export_lists;
        lists.lock().unwrap_or_else(PoisonError::into_inner).insert(candidate.file_path.clone(), scanned.clone());
        scanned
    });
    let Some(names) = exports else { return false };
    if names.contains(&candidate.name) {
        return false;
    }
    let line = file
        .as_ref()
        .and_then(|f| (candidate.start_line as usize).checked_sub(1).and_then(|i| f.lines.get(i)))
        .map_or("", String::as_str);
    let declaration = concat!(
        r"^\s*(?:declare\s+)?(?:async\s+)?",
        r"(?:function\*?|const|let|var|(?:abstract\s+)?class|interface|type|enum)\s"
    );
    !has_match(r"^\s*export\b", line) && has_match(declaration, line)
}
