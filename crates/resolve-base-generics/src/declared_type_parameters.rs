//! `declared_type_parameters`: the type parameters a declaration declares.

use std::sync::Arc;

use super::collect_cpp_templates::collect_cpp_templates;
use super::collect_go_receiver::collect_go_receiver;
use super::collect_head_brackets::collect_head_brackets;
use super::declaration_head::declaration_head;
use super::declared_parameters::DeclaredParameters;
use super::type_parameter_memo::TypeParameterMemo;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

fn read(node: &Node, ctx: &dyn ResolutionContext) -> DeclaredParameters {
    let mut names = DeclaredParameters::new();
    let Some(lines) = file_lines(ctx, &node.file_path) else {
        return names;
    };
    let head = declaration_head(node, &lines);
    // C++ declares them only in a `template <...>` head: the `<...>` after a C++ class's name is a specialization's
    // arguments.
    if node.language != Language::Cpp {
        collect_head_brackets(&head, &node.name, &mut names);
    }
    if node.language == Language::Go && node.kind == NodeKind::Method {
        collect_go_receiver(&head, &mut names);
    }
    if node.language == Language::Cpp {
        collect_cpp_templates(&lines, node.start_line, &mut names);
    }
    names
}

/// The type parameters `node` declares itself, read from its declaration head, after the memo.
pub(super) fn declared_type_parameters(
    node: &Node,
    ctx: &dyn ResolutionContext,
    memo: &TypeParameterMemo,
) -> Arc<DeclaredParameters> {
    if let Some(hit) = memo
        .declared
        .lock()
        .ok()
        .and_then(|d| d.get(&node.id).cloned())
    {
        return hit;
    }
    let names = Arc::new(read(node, ctx));
    if let Ok(mut declared) = memo.declared.lock() {
        declared.insert(node.id.clone(), Arc::clone(&names));
    }
    names
}
