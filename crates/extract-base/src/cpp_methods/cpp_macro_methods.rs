//! `cpp_macro_methods`: the fork's `cppMacroMethods`.

use std::collections::HashSet;
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

use regex::bytes::Regex;

use crate::cppmacro::scopes::scan_cpp_brace_scopes;
use super::heads::{cpp_definition_heads, cpp_type_text, normalize_cpp_return_type};
use super::macros::{cpp_code_scan, cpp_macro_directives, cpp_macro_invocations, expand_cpp_macro, live_macro};
use super::{compose_qualified_name, macro_method_id};
use ::source_model::js::js_regex;
use ::source_model::js::js_replace_all;
use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

/// The method nodes, and their `contains` edges, for every definition the file's own method-defining macros expand
/// to where `units` (`view` their `js_view`) invoke them at namespace scope. `parsed` is the text the parser saw
/// (after preParse, offsets unchanged), whose braces place each invocation. `nodes` are the file's extracted nodes:
/// the class a method's receiver names, and the ids already taken. Constructors and destructors are left out.
pub(crate) fn cpp_macro_methods(file_path: &str, units: &[u16], view: &[u8], parsed: &[u16], nodes: &[Node]) -> (Vec<Node>, Vec<Edge>) {
    static PASTE: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"\s*##\s*", ""));
    let (mut out_nodes, mut out_edges) = (Vec::new(), Vec::new());
    let Some(paste) = &*PASTE else { return (out_nodes, out_edges) };
    let (directives, _) = cpp_code_scan(units, view, None);
    let (macros, undefs) = cpp_macro_directives(units, &directives);
    let defining: Vec<_> =
        macros.iter().filter(|m| !cpp_definition_heads(&js_replace_all(&m.body, paste, |_| Vec::new())).is_empty()).collect();
    if defining.is_empty() {
        return (out_nodes, out_edges);
    }
    let Some(scopes) = scan_cpp_brace_scopes(parsed) else { return (out_nodes, out_edges) };
    let names: HashSet<String> = defining.iter().map(|m| m.name.clone()).collect();
    let mut taken: HashSet<String> = nodes.iter().map(|n| n.id.clone()).collect();
    let file_id = format!("file:{file_path}");
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    for call in cpp_macro_invocations(units, view, &names) {
        if !scopes.at_namespace_scope(call.at) {
            continue;
        }
        let Some(expansion) = live_macro(&defining, &undefs, &call.name, call.at).and_then(|m| expand_cpp_macro(m, &call.args)) else {
            continue;
        };
        let (start_line, start_column) = scopes.position_of(call.at);
        let (end_line, end_column) = scopes.position_of(call.end);
        let prefix = scopes.namespaces_at(call.at);
        for def in cpp_definition_heads(&expansion) {
            let receiver_last = def.receiver.rsplit("::").next().unwrap_or_default();
            if def.name == receiver_last || def.name.starts_with('~') {
                continue;
            }
            let id = macro_method_id(file_path, &def.name, start_line, start_column, &mut taken);
            out_edges.push(contains(&file_id, &id));
            // As for an out-of-line definition, the same-file class of the receiver's name holds it.
            let owner = nodes.iter().find(|n| {
                n.name == def.receiver
                    && n.file_path == file_path
                    && matches!(n.kind, NodeKind::Struct | NodeKind::Union | NodeKind::Class | NodeKind::Enum | NodeKind::Trait)
            });
            if let Some(owner) = owner {
                out_edges.push(contains(&owner.id, &id));
            }
            out_nodes.push(Node {
                id,
                kind: NodeKind::Method,
                qualified_name: compose_qualified_name(&prefix, &def.receiver, &def.name),
                name: def.name,
                file_path: file_path.to_string(),
                language: Language::Cpp,
                start_line,
                end_line,
                start_column,
                end_column,
                docstring: None,
                signature: Some(def.head),
                visibility: None,
                is_exported: None,
                is_async: None,
                is_static: None,
                is_abstract: None,
                decorators: None,
                type_parameters: None,
                return_type: normalize_cpp_return_type(&cpp_type_text(&def.return_text)),
                updated_at: now,
            });
        }
    }
    (out_nodes, out_edges)
}

/// A `contains` edge from `source` to `target`, with nothing else said.
fn contains(source: &str, target: &str) -> Edge {
    Edge { source: source.to_string(), target: target.to_string(), kind: EdgeKind::Contains, metadata: None, line: None, column: None, provenance: None }
}
