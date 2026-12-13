//! Whether the driver's built-in filter drops a dotted Python call.

use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{EdgeKind, Language, NodeKind, ReferenceKind};

use crate::is_python_imported_project_module::is_python_imported_project_module;
use crate::python_built_in_methods::PYTHON_BUILT_IN_METHODS;
use crate::python_built_in_types::PYTHON_BUILT_IN_TYPES;

/// Fork `^=\s*(?:[\[{]|(?:dict|list|set|tuple|frozenset)\s*\(|\(\s*\)|\([^()]*,)` (index.ts:3804): a signature
/// that binds a collection literal or constructor.
static COLLECTION: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^=\s*(?:[\[{]|(?:dict|list|set|tuple|frozenset)\s*\(|\(\s*\)|\([^()]*,)").ok()
});

/// Whether the fork's driver drops the Python call `r` as built-in (`isBuiltInOrExternal`'s Python dotted arm,
/// index.ts:3780-3818, asked at :1774-1777). The name splits at its first `.`, the receiver before it. Dropped: a
/// receiver that is a built-in type (`PYTHON_BUILT_IN_TYPES`); or a built-in method name (`PYTHON_BUILT_IN_METHODS`,
/// the whole rest after the dot) on a receiver the file binds as a module-scope collection (a Python variable or
/// constant of that qualified name in the file whose signature reads as a collection), or on one whose capitalized
/// name (`backend` → `Backend`) no Python class, struct or interface has, unless the receiver is a project module
/// the file imports (`is_python_imported_project_module`, :3698-3719): `ledger.append` after `from pkg import
/// ledger` is a call into the project, not `list.append`. Only call references are asked.
pub fn is_python_built_in_dropped_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    if r.language != Language::Python || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return false;
    }
    let Some((receiver, method)) = r.reference_name.split_once('.').filter(|(receiver, _)| !receiver.is_empty())
    else {
        return false;
    };
    if PYTHON_BUILT_IN_TYPES.contains(&receiver) {
        return true;
    }
    if !PYTHON_BUILT_IN_METHODS.contains(&method) {
        return false;
    }
    is_module_collection(receiver, r, ctx)
        || (!names_project_class(receiver, ctx) && !is_python_imported_project_module(r, receiver, ctx))
}

/// Fork index.ts:3797-3806: only this file's binding counts, since another module may reuse the name.
fn is_module_collection(receiver: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    ctx.get_nodes_by_name(receiver).iter().any(|n| {
        n.language == Language::Python
            && n.file_path == r.file_path
            && matches!(n.kind, NodeKind::Variable | NodeKind::Constant)
            && n.qualified_name == receiver
            && COLLECTION
                .as_ref()
                .is_some_and(|re| re.is_match(n.signature.as_deref().unwrap_or("")))
    })
}

/// Fork index.ts:3808-3812: a Python class, struct or interface named like the receiver with its first character
/// upper-cased.
fn names_project_class(receiver: &str, ctx: &dyn ResolutionContext) -> bool {
    let mut chars = receiver.chars();
    let capitalized: String = chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default();
    ctx.get_nodes_by_name(&capitalized).iter().any(|n| {
        n.language == Language::Python
            && matches!(n.kind, NodeKind::Class | NodeKind::Struct | NodeKind::Interface)
    })
}
