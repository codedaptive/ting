//! `template_parameters_around`: the template parameters in scope where a C or C++ declaration is declared.

use std::collections::HashSet;

use crate::collect_template_header::collect_template_header;
use resolve_cpp_syntax::cpp_parent_scope;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node, NodeKind};

/// Whether `cls` is a C or C++ class, struct or union written in `file` whose lines hold `line` (the fork's
/// `isCFamily`, `CLASS_KINDS` and line test in `templateParametersAround`, cpp-type-aliases.ts:505-506; a missing
/// end line is the start line).
fn is_class_around(cls: &Node, file: &str, line: u32) -> bool {
    matches!(cls.language, Language::C | Language::Cpp)
        && matches!(cls.kind, NodeKind::Class | NodeKind::Struct | NodeKind::Union)
        && cls.file_path == file
        && cls.start_line <= line
        && line <= cls.end_line.max(cls.start_line)
}

/// The names `node`'s own `template <…>` header declares and those of the class templates around it in its file
/// (fork `templateParametersAround`, cpp-type-aliases.ts:494-513), whatever the node's language: a C-labelled header
/// can hold C++ templates. Empty for a file that cannot be read.
pub(crate) fn template_parameters_around(node: &Node, ctx: &dyn ResolutionContext) -> HashSet<String> {
    let mut names = HashSet::new();
    let Some(source) = ctx.read_file(&node.file_path) else {
        return names;
    };
    let lines: Vec<&str> = source.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    collect_template_header(&lines, node.start_line, node.start_column, &mut names);
    let mut scope = cpp_parent_scope(&node.qualified_name);
    while !scope.is_empty() {
        for cls in ctx.get_nodes_by_qualified_name(scope) {
            if is_class_around(&cls, &node.file_path, node.start_line) {
                collect_template_header(&lines, cls.start_line, cls.start_column, &mut names);
            }
        }
        scope = cpp_parent_scope(scope);
    }
    names
}
