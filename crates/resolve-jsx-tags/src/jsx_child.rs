//! `jsx_child`: the component a JSX tag names, among every node that shares the name (4fdda779
//! callback-synthesizer.ts:2136-2198).

use ::shared_model::Node;

use resolve_import_scope::is_out_of_repo_import;
use resolve_synthesis_graph::is_manual_mock_hidden_from;

use resolve_jsx_files::ImportsOf;
use resolve_jsx_files::JsxFile;
use resolve_jsx_candidates::is_jsx_child_kind;
use resolve_jsx_files::language_for_jsx_file;
use crate::named_child::named_child;
use resolve_jsx_files::project_import;

/// What a tag `name` written in the file renders. A value the file declares under the name comes first: what it
/// loads or wraps, else the declaration itself (`declared_component`). Then a component, function or class of the
/// file (a manual mock's renders only in a test, #2455). Then a name the file imports from a package renders that
/// package's component, which is no node here. Then a name imported from a module of the project renders what
/// that module exports under it, through barrels and past a wrapper call; when it exports nothing the graph holds
/// as a component, only a namesake the module itself declares is it. Anything else is `named_child`'s to decide.
pub(crate) fn jsx_child(f: &JsxFile<'_>, name: &str, imports: ImportsOf<'_>) -> Option<Node> {
    if let Some(own) = f.own_value_of(name) {
        return Some(own.component.unwrap_or(own.declaration));
    }
    let candidates: Vec<Node> = f
        .ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| is_jsx_child_kind(n.kind) && !is_manual_mock_hidden_from(&n.file_path, f.file))
        .collect();
    if let Some(local) = candidates.iter().find(|n| n.file_path == f.file) {
        return Some(local.clone());
    }
    if imported_from_package(f, name) {
        return None;
    }
    if let Some((module, exported)) = project_import(f.ctx, f.cfg, f.mappings(), name, f.file) {
        if let Some(node) = f.export_of(&module, &exported) {
            return Some(node);
        }
        if let Some(in_module) = candidates.iter().find(|n| n.file_path == module) {
            return Some(in_module.clone());
        }
        if !candidates.is_empty() {
            return None;
        }
    }
    named_child(f, name, candidates, imports)
}

/// Whether the file imports `name` from a package outside the repository (`import { Button } from 'antd'`), the
/// test the name matcher applies to calls and values (4fdda779 callback-synthesizer.ts:2080-2091).
fn imported_from_package(f: &JsxFile<'_>, name: &str) -> bool {
    f.mappings()
        .iter()
        .find(|m| m.local_name == name)
        .is_some_and(|binding| {
            is_out_of_repo_import(f.ctx, f.cfg, &binding.source, f.file, language_for_jsx_file(f.file))
        })
}
