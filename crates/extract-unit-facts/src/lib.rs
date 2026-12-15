//! Enrich containment edges while the language extractor still owns the parsed tree.
mod bindings;
mod forward;
mod effects;
mod paths;
mod pattern;
mod tokens;
mod visibility;

use shared_model::facts::{FileFacts, FunctionFacts};
use shared_model::{EdgeKind, ExtractionResult, Language, NodeKind};
use std::collections::BTreeMap;
use tree_sitter::Node;
use visibility::{test_only, visible, visible_parents};
type Text<'s, 'a> = &'s dyn Fn(Node) -> &'a str;

/// Record definition and file facts on the extractor's existing edges. The supplied text
/// reader handles the tree's encoding, including UTF-16 recovery walks.
pub fn record<'a>(result: &mut ExtractionResult, root: Node, text: impl Fn(Node) -> &'a str) {
    let Some(file) = result.nodes.iter().find(|n| n.kind == NodeKind::File) else {
        return;
    };
    let python = file.language == Language::Python;
    let source: Text = &text;
    let mut facts = FileFacts::default();
    let mut identifiers = BTreeMap::new();
    let mut vars = BTreeMap::new();
    let mut aliases = BTreeMap::new();
    let mut pending = vec![(root, false)];
    while let Some((n, test)) = pending.pop() {
        let test = test || !python && test_only(n, source);
        let line = n.start_position().row as u32 + 1;
        match n.kind() {
            "function_definition" | "function_item" | "function_signature_item" => {
                if let Some(name) = n.child_by_field_name("name") {
                    identifiers.insert((line, text(name)), function(n, source, python, test));
                }
            }
            "struct_item" | "enum_item" if !test && visible(n, source) && visible_parents(n, source) => {
                if let Some(name) = n.child_by_field_name("name") {
                    facts.public_types.insert(text(name).into());
                }
            }
            "mod_item" if !test && visible(n, source) => {
                if let Some(name) = n.child_by_field_name("name") {
                    facts.modules.push(text(name).into());
                }
            }
            "assignment" if python => {
                paths::assign(n, &file.file_path, source, &mut vars);
                if n.parent()
                    .and_then(|p| p.parent())
                    .is_some_and(|p| p.kind() == "module")
                {
                    facts.constants = vars.clone();
                }
            }
            "import_statement" | "import_from_statement" | "use_declaration" if !test => {
                effects::aliases(n, source, &mut aliases);
                let exposed = if python {
                    n.parent() == Some(root)
                } else {
                    visible(n, source) && visible_parents(n, source)
                };
                facts.imports.push((line, text(n).into(), exposed));
            }
            "call" | "call_expression" if !test => {
                let Some(fun) = n.child_by_field_name("function") else {
                    continue;
                };
                let f = text(fun);
                if python && f.ends_with("sys.path.insert") {
                    let arg = n.child_by_field_name("arguments").and_then(|a| a.named_child(1));
                    if let Some(dir) = arg.and_then(|a| paths::value(a, &file.file_path, source, &vars)) {
                        facts.roots.push((line, dir));
                    } else if let Some((key, tail)) = arg.and_then(|a| paths::symbolic(a, source)) {
                        facts.symbolic.push((line, key, tail));
                    } else {
                        facts.unknown.push(line);
                    }
                }
                if let Some(call) = effects::effect(f, python, &aliases) {
                    facts.effects.push((line, call));
                }
            }
            _ => {}
        }
        pending.extend(
            (0..n.named_child_count())
                .rev()
                .filter_map(|i| n.named_child(i))
                .map(|c| (c, test)),
        );
    }
    let mut header = Some(facts);
    let nodes: BTreeMap<_, _> = result.nodes.iter().map(|n| (&n.id, n)).collect();
    for edge in result.edges.iter_mut().filter(|e| e.kind == EdgeKind::Contains) {
        if edge.source == file.id {
            if let Some(data) = header.take() {
                edge.metadata
                    .get_or_insert_default()
                    .insert("fileFacts".into(), serde_json::json!(data));
            }
        }
        let Some(node) = nodes.get(&edge.target) else { continue };
        if let Some(data) = identifiers.get(&(node.start_line, node.name.as_str())) {
            edge.metadata
                .get_or_insert_default()
                .insert("functionFacts".into(), serde_json::json!(data));
        }
    }
}

fn function(n: Node, text: Text, python: bool, test: bool) -> FunctionFacts {
    let public = if python {
        let parent = n.parent().filter(|p| p.kind() == "decorated_definition").unwrap_or(n);
        parent.parent().is_some_and(|p| p.kind() == "module")
    } else {
        visible(n, text) && visible_parents(n, text)
    };
    let mut names = std::collections::BTreeSet::new();
    let mut stack = vec![n];
    while let Some(child) = stack.pop() {
        if matches!(
            child.kind(),
            "identifier" | "type_identifier" | "crate" | "super" | "self"
        ) {
            names.insert(text(child).to_owned());
        }
        stack.extend((0..child.named_child_count()).filter_map(|i| child.named_child(i)));
    }
    FunctionFacts {
        version: shared_model::facts::FUNCTION_FACTS_VERSION,
        forwarded: forward::forwarded(n, text, python),
        body: n
            .child_by_field_name("body")
            .filter(|b| !b.has_error())
            .map(|b| tokens::body(b, text, python)),
        public: public && !test,
        test,
        identifiers: names,
    }
}
