//! A shallow form scan for exports and static server macros, not an alternate AST walker.

use super::{atom_text, ErlangState};
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;
use std::collections::{HashMap, HashSet};

pub fn read_module_facts(root: Node, source: &WalkSource<'_>, path: &str) -> ErlangState {
    let mut state = ErlangState::default();
    let mut self_macros = HashSet::new();
    let mut atom_macros = HashMap::new();
    let mut cursor = root.walk();
    for form in root.named_children(&mut cursor) {
        match form.kind() {
            "compile_options_attribute" if source.node_text(form).contains("export_all") => state.export_all = true,
            "export_attribute" => {
                let mut cursor = form.walk();
                for fa in form.named_children(&mut cursor).filter(|n| n.kind() == "fa") {
                    let Some(function) = fa.child_by_field_name("fun") else {
                        continue;
                    };
                    let mut name = atom_text(function, source);
                    if let Some(arity) = fa.child_by_field_name("arity").and_then(|a| a.child_by_field_name("value")) {
                        name.push('/');
                        name.push_str(source.node_text(arity));
                    }
                    state.exports.insert(name);
                }
            }
            "pp_define" => read_server_macro(form, source, &mut self_macros, &mut atom_macros),
            _ => {}
        }
    }
    // A name defined as `?MODULE` targets the own module even when an atom definition of the same name comes
    // before or after it: the pin checks its self set before its atom map (f2b04c92 tree-sitter.ts:5279-5280).
    let own_module = path.rsplit('/').next().unwrap_or(path).trim_end_matches(".erl").to_string();
    state.server_macros = atom_macros;
    for name in self_macros {
        state.server_macros.insert(name, own_module.clone());
    }
    state
}

/// Sorts one `-define` into the `?MODULE` set or the atom map, where a later atom definition replaces an
/// earlier one (tree-sitter.ts:5257-5276).
fn read_server_macro(
    form: Node,
    source: &WalkSource<'_>,
    self_macros: &mut HashSet<String>,
    atom_macros: &mut HashMap<String, String>,
) {
    let name = form.child_by_field_name("lhs").and_then(|n| n.child_by_field_name("name"));
    let (Some(name), Some(replacement)) = (name, form.child_by_field_name("replacement")) else {
        return;
    };
    let name = source.node_text(name).to_string();
    match replacement.kind() {
        "macro_call_expr" if replacement.child_by_field_name("name").is_some_and(|n| source.node_text(n) == "MODULE") => {
            self_macros.insert(name);
        }
        "atom" => {
            atom_macros.insert(name, atom_text(replacement, source));
        }
        _ => {}
    }
}
