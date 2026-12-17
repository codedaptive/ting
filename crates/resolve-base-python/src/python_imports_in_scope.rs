//! The import mappings a dotted Python reference can read, given how the code around it binds its receiver.

use std::collections::BTreeSet;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ImportMapping, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, ReferenceKind};

use resolve_base_python_scope::{python_global_bindings, PythonBinding};
use crate::receiver_binding::{python_receiver_binding, PythonReceiverBinding};

/// The mappings of `imports` (the file's) that the dotted Python reference `r` can read (fork `pythonImportsInScope`,
/// import-resolver.ts:3649-3680). A mapping binds the receiver (the name before the first `.`) when its local name
/// is the receiver, or when it is a namespace `import receiver.sub` (listed under `sub`). Other languages, import
/// references, undotted names and receivers no mapping binds keep every mapping. Then, by `python_receiver_binding`:
/// - `Local`: the receiver's mappings are dropped;
/// - `Module`: when the receiver's mappings disagree, a from-import of it whose key the module scope (or a function
///   declaring it `global`) does not bind is dropped, unless that would drop them all;
/// - a function-local import keeps only the receiver's mappings binding it the same way: `Namespace { module }` the
///   namespace mappings binding that module (`import x as receiver`'s source, or `receiver` for `import receiver.sub`),
///   `Import { source, exported_name }` the from-imports of that source and name.
pub fn python_imports_in_scope(
    r: &UnresolvedRef,
    imports: &[ImportMapping],
    ctx: &dyn ResolutionContext,
) -> Vec<ImportMapping> {
    let receiver = match r.reference_name.split_once('.') {
        Some((receiver, _)) if !receiver.is_empty() => receiver,
        _ => return imports.to_vec(),
    };
    if r.language != Language::Python || r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports) {
        return imports.to_vec();
    }
    let binds = |m: &ImportMapping| {
        m.local_name == receiver
            || (m.is_namespace
                && m.source.split('.').next() == Some(receiver)
                && m.source.rsplit('.').next() == Some(m.local_name.as_str()))
    };
    if !imports.iter().any(binds) {
        return imports.to_vec();
    }
    let binding = python_receiver_binding(receiver, r, ctx);
    if binding != PythonReceiverBinding::Module {
        return imports
            .iter()
            .filter(|m| !binds(m) || binds_alike(&binding, m, receiver))
            .cloned()
            .collect();
    }
    let receiver_keys: BTreeSet<String> = imports.iter().filter(|m| binds(m)).map(key_of).collect();
    if receiver_keys.len() < 2 {
        return imports.to_vec();
    }
    let module_level: BTreeSet<String> = python_global_bindings(receiver, &r.file_path, ctx)
        .into_iter()
        .filter_map(|b| match b {
            PythonBinding::Import { key } => Some(key),
            _ => None,
        })
        .collect();
    let kept: Vec<ImportMapping> = imports
        .iter()
        .filter(|m| !binds(m) || m.is_namespace || module_level.contains(&key_of(m)))
        .cloned()
        .collect();
    if kept.iter().any(binds) {
        kept
    } else {
        imports.to_vec()
    }
}

/// Whether the receiver's mapping `m` binds it as the function-local `binding` does (import-resolver.ts:3671-3678).
fn binds_alike(binding: &PythonReceiverBinding, m: &ImportMapping, receiver: &str) -> bool {
    match binding {
        PythonReceiverBinding::Namespace { module } => {
            m.is_namespace && (if m.local_name == receiver { m.source.as_str() } else { receiver }) == module
        }
        PythonReceiverBinding::Import { source, exported_name } => {
            !m.is_namespace && m.source == *source && m.exported_name == *exported_name
        }
        PythonReceiverBinding::Local | PythonReceiverBinding::Module => false,
    }
}

/// A mapping keyed as `python_line_bindings` keys an import: `source:*` for a namespace, else `source:exported`.
fn key_of(m: &ImportMapping) -> String {
    let name = if m.is_namespace { "*" } else { m.exported_name.as_str() };
    format!("{}:{name}", m.source)
}
